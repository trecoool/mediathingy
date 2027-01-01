//! Brings the database in line with Syncthing's index, reading only the `.nfo` files that changed.
use crate::dates::seconds;
use crate::db::Db;
use crate::error::Error;
use crate::nfo::{self, Nfo};
use crate::rows::{detail, nfo_files};
use crate::titles::{self, File, Title};
use crate::tree;
use rusqlite::params;
use std::collections::{BTreeMap, HashMap};

/// Files read between two parses, to bound memory.
const BATCH: usize = 256;

/// Where the index and the files come from.
pub trait Source {
    /// Answer of `/rest/db/browse` for one library.
    fn browse(&self, library: &str) -> Result<Vec<u8>, Error>;

    /// Same order as `paths`.
    fn read_many(&self, paths: &[&str]) -> Vec<Result<Vec<u8>, String>>;

    /// Told between the batches of a long reading: `.nfo` files read so far, of all those of the library.
    fn reading(&self, _library: &str, _done: usize, _total: usize) {}

    /// False for artwork that is never synced here, so that another image is chosen.
    fn shown(&self, _image: &str) -> bool {
        true
    }
}

struct Cached {
    /// "" when it has to be read again.
    stamp: String,
    data: Nfo,
}

type Cache = HashMap<String, Cached>;

/// Same for the same version of a file, whatever the time zone of the device.
fn stamp(file: &File) -> String {
    let modified = seconds(&file.modified).map_or_else(|| file.modified.clone(), |s| s.to_string());
    format!("{} {modified}", file.size)
}

impl Db {
    /// Tells whether anything shown changed. On an error the known titles stay as they were.
    pub fn update(&mut self, library: &str, source: &dyn Source) -> Result<bool, Error> {
        if library.is_empty() || library.starts_with('.') || library.contains('/') {
            return Err(Error::BadPath(library.into()));
        }
        let nodes = tree::parse(&source.browse(library)?)?;
        if nodes.is_empty() {
            let known = self.count(library)?;
            return if known > 0 { Err(Error::Emptied(library.into())) } else { Ok(false) };
        }
        let titles = titles::build(library, &nodes);
        let wanted: BTreeMap<&str, &File> = titles.iter().flat_map(nfo_files).map(|f| (f.path.as_str(), f)).collect();
        let mut cache = self.cached(library)?;
        let gone: Vec<String> = cache.keys().filter(|path| !wanted.contains_key(path.as_str())).cloned().collect();
        self.read_changed(library, &wanted, &mut cache, source)?;
        self.store(library, &titles, &cache, &gone, source)
    }

    fn count(&self, library: &str) -> Result<i64, Error> {
        Ok(self.connection.query_row("SELECT count(*) FROM title WHERE library = ?1", [library], |r| r.get(0))?)
    }

    fn cached(&self, library: &str) -> Result<Cache, Error> {
        let mut query = self.connection.prepare_cached("SELECT path, stamp, data FROM nfo WHERE library = ?1")?;
        let mut rows = query.query([library])?;
        let mut cache = Cache::new();
        while let Some(row) = rows.next()? {
            let data = serde_json::from_str(&row.get::<_, String>(2)?)?;
            cache.insert(row.get(0)?, Cached { stamp: row.get(1)?, data });
        }
        Ok(cache)
    }

    fn store(
        &mut self,
        library: &str,
        titles: &[Title],
        cache: &Cache,
        gone: &[String],
        source: &dyn Source,
    ) -> Result<bool, Error> {
        let change = self.connection.transaction()?;
        let mut changed = false;
        {
            let mut query = change.prepare_cached("SELECT id, row, detail FROM title WHERE library = ?1")?;
            let known = query.query_map([library], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))?;
            let mut known: HashMap<String, (String, String)> = known.collect::<Result<_, _>>()?;
            let mut put = change.prepare_cached("INSERT OR REPLACE INTO title VALUES (?1, ?2, ?3, ?4)")?;
            for title in titles {
                let detail = detail(title, &|path| cache.get(path).map(|c| &c.data), &|image| source.shown(image));
                let json = (serde_json::to_string(&detail.row)?, serde_json::to_string(&detail)?);
                if known.remove(&title.id).as_ref() != Some(&json) {
                    put.execute(params![title.id, library, json.0, json.1])?;
                    changed = true;
                }
            }
            for id in known.keys() {
                change.execute("DELETE FROM title WHERE id = ?1", [id])?;
                changed = true;
            }
            for path in gone {
                change.execute("DELETE FROM nfo WHERE path = ?1", [path])?;
            }
        }
        change.commit()?;
        Ok(changed)
    }

    /// A file that cannot be read keeps its last known content and is asked for again next time.
    /// Saved batch by batch: an interrupted first update goes on from there.
    fn read_changed(
        &mut self,
        library: &str,
        wanted: &BTreeMap<&str, &File>,
        cache: &mut Cache,
        source: &dyn Source,
    ) -> Result<(), Error> {
        let is_new = |file: &File| cache.get(&file.path).is_none_or(|c| c.stamp != stamp(file));
        let changed: Vec<&File> = wanted.values().copied().filter(|f| is_new(f)).collect();
        let mut left = changed.len();
        for files in changed.chunks(BATCH) {
            if left < changed.len() {
                source.reading(library, wanted.len() - left, wanted.len());
            }
            let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
            let contents = source.read_many(&paths);
            let batch = self.connection.transaction()?;
            for (file, bytes) in files.iter().zip(contents) {
                let Ok(bytes) = bytes else { continue };
                left -= 1;
                // Another size than announced: the new version is not downloaded yet.
                let stamp = if bytes.len() as u64 == file.size { stamp(file) } else { String::new() };
                let data = nfo::parse(&bytes);
                if cache.get(&file.path).is_some_and(|c| c.stamp == stamp && c.data == data) {
                    continue;
                }
                batch.prepare_cached("INSERT OR REPLACE INTO nfo VALUES (?1, ?2, ?3, ?4)")?.execute(params![
                    file.path,
                    library,
                    stamp,
                    serde_json::to_string(&data)?
                ])?;
                cache.insert(file.path.clone(), Cached { stamp, data });
            }
            batch.commit()?;
        }
        Ok(())
    }
}

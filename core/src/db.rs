//! SQLite cache of what the page shows. Deleting it loses nothing: the next update rebuilds it.
use crate::error::Error;
use crate::ignore::Tick;
use crate::names::parent;
use crate::rows::{Detail, Row};
use rusqlite::{params, Connection, ErrorCode, OptionalExtension};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// To be raised when a table or a stored struct changes.
const VERSION: i64 = 4;
const SCHEMA: &str = "
    CREATE TABLE title (id TEXT PRIMARY KEY, library TEXT NOT NULL, row TEXT NOT NULL, detail TEXT NOT NULL);
    CREATE INDEX title_library ON title (library);
    CREATE TABLE nfo (path TEXT PRIMARY KEY, library TEXT NOT NULL, stamp TEXT NOT NULL, data TEXT NOT NULL);
    CREATE INDEX nfo_library ON nfo (library);
";

/// Open one handle to read and another to update: reading never waits for an update.
pub struct Db {
    pub(crate) connection: Connection,
}

impl Db {
    /// Rebuilds a damaged database or one of another version.
    pub fn open(path: &Path) -> Result<Db, Error> {
        match Db::usable(path) {
            Ok(Some(db)) => return Ok(db),
            Ok(None) => {}
            Err(e) if matches!(e.sqlite_error_code(), Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase)) => {}
            Err(e) => return Err(e.into()),
        }
        for suffix in ["", "-wal", "-shm", "-journal"] {
            let mut file = path.as_os_str().to_owned();
            file.push(suffix);
            match std::fs::remove_file(PathBuf::from(file)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(Error::Db(e.to_string())),
                _ => {}
            }
        }
        Db::usable(path)?.ok_or_else(|| Error::Db("could not be rebuilt".into()))
    }

    /// None when the file has to be replaced.
    fn usable(path: &Path) -> rusqlite::Result<Option<Db>> {
        let mut connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(10))?;
        let tables: i64 = connection.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get(0))?;
        if tables == 0 {
            let created = connection.transaction()?;
            created.execute_batch(SCHEMA)?;
            created.pragma_update(None, "user_version", VERSION)?;
            created.commit()?;
        }
        let version: i64 = connection.pragma_query_value(None, "user_version", |r| r.get(0))?;
        let check: String = connection.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
        if version != VERSION || check != "ok" {
            return Ok(None);
        }
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
        Ok(Some(Db { connection }))
    }

    /// Libraries holding at least one title, by name.
    pub fn libraries(&self) -> Result<Vec<String>, Error> {
        let mut query = self.connection.prepare_cached("SELECT DISTINCT library FROM title ORDER BY library")?;
        let names = query.query_map([], |r| r.get(0))?;
        Ok(names.collect::<Result<_, _>>()?)
    }

    /// Unsorted.
    pub fn library(&self, library: &str) -> Result<Vec<Row>, Error> {
        let mut query = self.connection.prepare_cached("SELECT row FROM title WHERE library = ?1")?;
        let rows = query.query_map([library], |r| r.get::<_, String>(0))?;
        rows.map(|json| Ok(serde_json::from_str(&json?)?)).collect()
    }

    pub fn item(&self, id: &str) -> Result<Detail, Error> {
        let mut query = self.connection.prepare_cached("SELECT detail FROM title WHERE id = ?1")?;
        let json: Option<String> = query.query_row([id], |r| r.get(0)).optional()?;
        Ok(serde_json::from_str(&json.ok_or_else(|| Error::NotFound(id.into()))?)?)
    }

    /// The titles holding these ticks, each once. A tick on something no longer in the library is left out.
    pub fn titles_of<'t>(&self, ticks: impl IntoIterator<Item = &'t Tick>) -> Result<Vec<Detail>, Error> {
        let mut titles = BTreeMap::new();
        for tick in ticks {
            let mut id = tick.path();
            while !id.is_empty() && !titles.contains_key(id) {
                match self.item(id) {
                    Ok(title) => drop(titles.insert(id, title)),
                    Err(Error::NotFound(_)) => id = parent(id),
                    Err(e) => return Err(e),
                }
            }
        }
        Ok(titles.into_values().collect())
    }

    /// Forgets a library the user no longer shows. Media files are not touched.
    pub fn forget(&mut self, library: &str) -> Result<(), Error> {
        let change = self.connection.transaction()?;
        change.execute("DELETE FROM title WHERE library = ?1", params![library])?;
        change.execute("DELETE FROM nfo WHERE library = ?1", params![library])?;
        Ok(change.commit()?)
    }
}

// Invented titles, generated from their position. Any likeness to a real work is accidental.
const places = "Vaskeld Orrowmere Brévonne Tamsyr Quillhaven Ðornvik Ishkara Pellamy Zorrín Hallowfen Merrowdun Ålsund-Ytre Corvessa Nemblay Tirrovar Óskelen Farrowick Lüntzheim Sableau Yndremoor Karvalho-Sur Whinbarrow Époline Drosselkamp".split(" ");
const things = "Lantern Ferryman Orchard Cartographer Winter Signal Beekeeper Tide Stairwell Clockmaker Harbour Sparrow Telegram Quarry Lighthouse Umbrella Archivist Comet Bakery Chandelier Tollgate Aviary Submarine Metronome".split(" ");
const moods = "Quiet Borrowed Seventh Crooked Paper Hollow Salted Unfinished Copper Distant Patient Velvet Drowsy Electric Frozen Gentle".split(" ");
const names = ["Ilse Marrowby", "Tomás Querrel", "Anouk Désirat", "Hjalmar Østvik", "Priya Vantongeren", "Bram Colliery", "Wenna Thackerel", "Zoé Lambrusque"];
const kinds = ["Adventure", "Animation", "Comedy", "Crime", "Drama", "Family", "Fantasy", "History", "Mystery", "Romance", "Science fiction", "Thriller"];
const ratings = ["", "U", "PG", "12", "16", "18"];
const lands = ["Vaskeld", "Pellamy", "Ishkara", "Époline"];
const sentences = [
  "A retired surveyor receives a map of a town that does not exist yet.",
  "Two sisters keep the last ferry running through the longest winter anyone remembers.",
  "When the bells stop, nobody in the valley agrees on who should repair them.",
  "The new tenant claims to have lived there for sixty years.",
  "What starts as a dispute over a hedge ends with the whole street building a boat.",
  "She has nine days, one working radio and a goat that won't leave.",
  "Nobody expected the choir to arrive early, least of all the choir.",
];
const long = [
  "The Extraordinary and Mostly Accurate Account of the Clockmaker's Apprentice Who Refused to Come Down from the Tower of Orrowmere Until Spring",
  "Donaudampfwollhandkrabbenfischereigenossenschaftsversammlung",
  "L’Été où grand-mère Époline a rebâti, pierre après pierre, le phare de Brévonne",
];

function random(seed) {
  return () => {
    seed = seed + 0x6d2b79f5 | 0;
    let t = Math.imul(seed ^ seed >>> 15, 1 | seed);
    t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t;
    return ((t ^ t >>> 14) >>> 0) / 4294967296;
  };
}

function tools(seed) {
  const next = random(seed);
  const below = n => Math.floor(next() * n);
  return { below, chance: share => next() < share, pick: list => list[below(list.length)] };
}

function titleAt(index, { below }) {
  if (index < long.length) return long[index];
  const place = places[index % places.length], thing = things[Math.floor(index / 7) % things.length], mood = moods[Math.floor(index / 3) % moods.length];
  return [`The ${mood} ${thing} of ${place}`, `${mood} ${thing}s`, `${/^[AEIOU]/.test(thing) ? "An" : "A"} ${thing} for ${place}`, `${place}, ${1890 + index % 120}`,
    `Le ${thing} de ${place}`, `The ${place} ${thing}`, `${mood} ${place}`][below(7)];
}

/** Another person for each of the 64 first numbers. */
const person = n => names[n % 8].split(" ")[0] + " " + names[(n + Math.floor(n / 8)) % 8].split(" ")[1];

/** The first title has a long cast, the second one none. */
function more(index, bare) {
  const t = tools(index * 104729 + 5), actors = bare || index === 1 ? 0 : index === 0 ? 15 : 1 + t.below(9), from = t.below(40);
  const cast = Array.from({ length: actors }, (_, i) => ({ name: person(from + i), role: t.chance(.15) ? "" : t.pick(things) }));
  if (bare) return { cast, writers: [], tagline: "", studios: [], countries: [], imdb: "" };
  return { cast, writers: Array.from({ length: t.below(4) }, (_, i) => person(from + 20 + i)), tagline: t.chance(.5) ? t.pick(sentences) : "",
    studios: t.chance(.8) ? [`${t.pick(moods)} ${t.pick(things)} Pictures`] : [], countries: t.chance(.8) ? [t.pick(lands)] : [],
    imdb: index === 0 || t.chance(.7) ? `tt9999${String(index).padStart(4, "0")}` : "" };
}

const two = n => String(n).padStart(2, "0");
const day = ({ below }, from, to) => `${from + below(to - from + 1)}-${two(1 + below(12))}-${two(1 + below(28))}`;
const plot = ({ below, pick }) => Array.from({ length: 1 + below(4) }, () => pick(sentences)).join(" ");
const video = (path, size, more) => ({ path, file: path.split("/").pop(), title: "", season: null, episode: null, plot: "", size, ...more });

const reference = path => `${81000 + path.length}-1714551630/${path}`;

function base(library, index, seed, taken) {
  const t = tools(seed + index * 7919), bare = index % 37 === 5;
  let title = titleAt(index, t);
  const year = bare ? null : 1931 + t.below(95);
  let id = `${library}/${title}${year ? ` (${year})` : ""}`;
  if (taken.has(id)) { title += ` ${index}`; id = `${library}/${title}${year ? ` (${year})` : ""}`; }
  taken.add(id);
  const image = (name, share) => !bare && t.chance(share) ? reference(`${id}/${name}.jpg`) : null;
  const added = `${day(t, 2016, 2025)} ${two(t.below(24))}:${two(t.below(60))}:00`;
  return { t, bare, detail: {
    id, title, year, original: t.chance(.12) ? `${t.pick(places)} ${t.pick(things).toLowerCase()}` : "", sort: "",
    poster: index % 53 === 9 ? reference(`${id}/broken.jpg`) : image("poster", .97), added, latest: added,
    released: year ? (t.chance(.8) ? day(t, year, year) : String(year)) : "",
    rating: bare || t.chance(.05) ? null : 3 + t.below(65) / 10, critic: bare || t.chance(.3) ? null : 15 + t.below(85),
    parental: bare ? "" : t.pick(ratings), runtime: bare ? null : 62 + t.below(130), count: 0, size: 0,
    plot: bare ? "" : plot(t), genres: bare ? [] : [...new Set([t.pick(kinds), t.pick(kinds)])], directors: bare ? [] : [t.pick(names)],
    ...more(index, bare),
    banner: image("banner", .6), groups: [] } };
}

function finish(detail) {
  const videos = detail.groups.filter(group => !group.extra).flatMap(group => group.videos);
  detail.count = videos.length;
  detail.size = videos.reduce((sum, { size }) => sum + size, 0);
  return detail;
}

const group = (path, name, videos, more) => ({ path, name, season: null, extra: false, poster: null, videos, ...more });
const extras = (id, t) => group(`${id}/featurettes`, "featurettes", Array.from({ length: 1 + t.below(5) }, (_, i) =>
  video(`${id}/featurettes/Behind the ${t.pick(things).toLowerCase()} ${i + 1}.mkv`, 4e7 + t.below(6e8))), { extra: true });

const taken = new Set();

export function movie(library, index) {
  const { t, bare, detail } = base(library, index, 11, taken), { id, title } = detail;
  if (bare) { // loose video, without a folder of its own
    detail.id = `${id}.mkv`;
    detail.groups.push(group(detail.id, "", [video(detail.id, 7e8 + t.below(4e9))]));
    return finish(detail);
  }
  const parts = t.chance(.04) ? 2 : 1;
  detail.groups.push(group(id, "", Array.from({ length: parts }, (_, i) =>
    video(`${id}/${title}${parts > 1 ? ` - part ${i + 1}` : ""}.mkv`, 7e8 + t.below(1.4e10), { plot: parts > 1 ? "" : detail.plot }))));
  if (t.chance(.25)) detail.groups.push(extras(id, t));
  return finish(detail);
}

function season(id, title, t, n, bare) {
  const path = `${id}/${n ? `Season ${two(n)}` : "Specials"}`;
  const episodes = Array.from({ length: n ? 6 + t.below(18) : 1 + t.below(4) }, (_, i) =>
    video(`${path}/${title} S${two(n)}E${two(i + 1)}.mkv`, 2e8 + t.below(2.4e9), {
      season: n, episode: i + 1, plot: bare || t.chance(.2) ? "" : plot(t),
      title: bare || t.chance(.1) ? "" : t.chance(.04) ? long[0] : `${t.pick(moods)} ${t.pick(things).toLowerCase()}` }));
  return group(path, n ? `Season ${n}` : "Specials", episodes, { season: n, poster: t.chance(.8) && !bare ? reference(`${id}/season${two(n)}-poster.jpg`) : null });
}

export function show(library, index) {
  const { t, bare, detail } = base(library, index, 977, taken), { id, title } = detail;
  const seasons = index === 0 ? 12 : 1 + t.below(6);
  if (index === 0 || t.chance(.4)) detail.groups.push(season(id, title, t, 0, bare));
  for (let n = 1; n <= seasons; n++) detail.groups.push(season(id, title, t, n, bare));
  if (index === 0 || t.chance(.3)) detail.groups.push(extras(id, t));
  detail.latest = `${day(t, 2025, 2026)} 12:00:00`;
  return finish(detail);
}

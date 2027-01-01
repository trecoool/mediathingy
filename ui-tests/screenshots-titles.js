// Real films for the README's pictures, all free to show. Served by screenshots.py in place of ui/sample-titles.js.
const films = [
  ["The Cabinet of Dr. Caligari", 1920], ["The Kid", 1921], ["Metropolis", 1927], ["Safety Last!", 1923], ["Big Buck Bunny", 2008], ["The Gold Rush", 1925],
  ["The Phantom of the Opera", 1925], ["The Lost World", 1925], ["Wings", 1927], ["Sunrise: A Song of Two Humans", 1927], ["Detour", 1945], ["Plan 9 from Outer Space", 1957],
  ["House on Haunted Hill", 1959], ["Charade", 1963], ["Carnival of Souls", 1962], ["His Girl Friday", 1940], ["D.O.A.", 1950], ["Battleship Potemkin", 1925],
  ["The Circus", 1928], ["The Cameraman", 1928], ["The Navigator", 1924], ["Steamboat Bill, Jr.", 1928], ["The General", 1926], ["The Freshman", 1925],
  ["The Thief of Bagdad", 1924], ["The Mark of Zorro", 1920], ["The Ten Commandments", 1923], ["Ben-Hur: A Tale of the Christ", 1925], ["The Lodger: A Story of the London Fog", 1927],
  ["Sintel", 2010], ["Tears of Steel", 2012], ["Sherlock Jr.", 1924], ["Cosmos Laundromat", 2015], ["The Hunchback of Notre Dame", 1923],
];
const shows = [
  { title: "Flash Gordon", year: 1936, runtime: 20, directors: ["Frederick Stephani"], studios: ["Universal Pictures"], countries: ["United States"],
    genres: ["Adventure", "Science fiction"], plot: "A strange planet is rushing toward the Earth. Flash Gordon, Dale Arden and Dr. Zarkov fly there by rocket, and face its ruler, Ming the Merciless.",
    cast: [["Buster Crabbe", "Flash Gordon"], ["Jean Rogers", "Dale Arden"], ["Charles Middleton", "Ming the Merciless"], ["Priscilla Lawson", "Princess Aura"], ["Frank Shannon", "Dr. Zarkov"]].map(([name, role]) => ({ name, role })),
    episodes: ["The Planet of Peril", "The Tunnel of Terror", "Captured by Shark Men", "Battling the Sea Beast", "The Destroying Ray", "Flaming Torture", "Shattering Doom",
      "Tournament of Death", "Fighting the Fire Dragon", "The Unseen Peril", "In the Claws of the Tigron", "Trapped in the Turret", "Rocketing to Earth"] },
];
export const counts = { films: films.length, series: shows.length };

const two = n => String(n).padStart(2, "0"), size = (i, from, to) => from + (i * 7919 % 100) / 100 * (to - from);
const video = (path, size, more) => ({ path, file: path.split("/").pop(), title: "", season: null, episode: null, plot: "", size, ...more });
const group = (path, name, videos, season = null, poster = null) => ({ path, name, season, extra: false, poster, videos });

function detail(library, { title, year, ...more }, groupsOf) {
  const id = `${library}/${title} (${year})`, groups = groupsOf(id), videos = groups.flatMap(group => group.videos);
  return { id, title, year, original: "", sort: "", poster: id, banner: null, added: "2026-01-01 12:00:00", latest: "2026-01-01 12:00:00", released: String(year),
    rating: null, critic: null, parental: "", runtime: null, plot: "", genres: [], directors: [], cast: [], writers: [], tagline: "", studios: [], countries: [], imdb: "",
    ...more, groups, count: videos.length, size: videos.reduce((sum, { size }) => sum + size, 0) };
}

export const movie = (library, i) => detail(library, { title: films[i][0], year: films[i][1] },
  id => [group(id, "", [video(`${id}/${id.split("/")[1]}.mkv`, size(i + 1, 1e9, 9e9))])]);

export const show = (library, i) => detail(library, shows[i], id => [group(`${id}/Season 01`, "Season 1", shows[i].episodes.map((title, e) =>
  video(`${id}/Season 01/${shows[i].title} S01E${two(e + 1)}.mkv`, size(e + 1, 4e8, 7e8), { title, season: 1, episode: e + 1 })), 1, id)]);

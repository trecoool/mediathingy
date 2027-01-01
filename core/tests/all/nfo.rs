use mediathingy_core::nfo::{parse, Nfo};

fn read(text: &str) -> Nfo {
    parse(text.as_bytes())
}

#[test]
fn whole_film() {
    let nfo = read(
        "\u{feff}<?xml version=\"1.0\"?>\n<!-- made up <title>No</title> -->\n<Movie>
        <title>Quiet Harbour</title><originaltitle>Port calme</originaltitle><sorttitle>harbour 1</sorttitle>
        <year>1999</year><premiered>1999-04-02</premiered><dateadded>2023-01-02 03:04:05</dateadded>
        <plot><![CDATA[Boats & <b>fog</b> &amp; more]]></plot><runtime>95 min</runtime><mpaa>PG</mpaa>
        <rating>7.46</rating><criticrating>81</criticrating>
        <genre>Drama</genre><genre>Drama</genre><genre>Sea</genre>
        <director>A. One</director><director>B. Two</director><director>C. Three</director><director>D. Four</director>
        </Movie>",
    );
    assert_eq!(
        (nfo.title.as_str(), nfo.original.as_str(), nfo.sort.as_str()),
        ("Quiet Harbour", "Port calme", "harbour 1")
    );
    assert_eq!(
        (nfo.year, nfo.released.as_str(), nfo.added.as_str()),
        (Some(1999), "1999-04-02", "2023-01-02 03:04:05")
    );
    assert_eq!(nfo.plot, "Boats & <b>fog</b> &amp; more");
    assert_eq!((nfo.runtime, nfo.rating, nfo.critic, nfo.parental.as_str()), (Some(95), Some(7.5), Some(81.0), "PG"));
    assert_eq!(nfo.genres, ["Drama", "Sea"]);
    assert_eq!(nfo.directors, ["A. One", "B. Two", "C. Three"]);
    assert!(!nfo.is_episode);
}

#[test]
fn nested_blocks_do_not_leak() {
    let nfo = read(
        "<movie><set><title>The Set</title><name>Set</name></set><actor><name>X</name><title>Dr</title></actor>
        <fileinfo><streamdetails><video><title>Track</title><runtime>3</runtime></video></streamdetails></fileinfo>
        <plot>Real</plot></movie>",
    );
    assert_eq!((nfo.title.as_str(), nfo.plot.as_str(), nfo.runtime), ("", "Real", None));
}

#[test]
fn ratings() {
    assert_eq!(
        read("<movie><ratings><rating><value>7.5</value><votes>9</votes></rating></ratings></movie>").rating,
        Some(7.5)
    );
    let several = "<movie><ratings><rating name='a' max='100'><value>91</value></rating>
        <rating name=\"b\" max=\"10\"><value>6,4</value></rating></ratings></movie>";
    assert_eq!(read(several).rating, Some(6.4));
    let chosen = "<movie><ratings><rating max=\"100\" default=\"true\"><value>91</value></rating>
        <rating max=\"10\"><value>6</value></rating></ratings></movie>";
    assert_eq!(read(chosen).rating, Some(9.1));
    for none in ["<rating>0</rating>", "<rating>12</rating>", "<rating>NaN</rating>", "<rating/>", "<ratings />"] {
        assert_eq!(read(&format!("<movie>{none}</movie>")).rating, None, "{none}");
    }
}

#[test]
fn several_episodes_in_one_file() {
    let nfo = read(
        "<episodedetails><title>Fog</title><season>1</season><episode>3</episode><plot>One.</plot></episodedetails>
        <episodedetails><title>Rain</title><season>1</season><episode>4</episode><plot>Two.</plot></episodedetails>",
    );
    assert!(nfo.is_episode);
    assert_eq!((nfo.title.as_str(), nfo.plot.as_str()), ("Fog / Rain", "One.\n\nTwo."));
    assert_eq!((nfo.season, nfo.episode), (Some(1), Some(3)));
}

#[test]
fn unknown_numbers_are_absent() {
    let nfo = read(
        "<episodedetails><season>-1</season><episode></episode><year>?</year><runtime>1h</runtime></episodedetails>",
    );
    assert_eq!((nfo.season, nfo.episode, nfo.year, nfo.runtime), (None, None, None, None));
}

#[test]
fn broken_markup() {
    let nfo = read("<movie><title>Fog & Rain <3</title><plot>Never closed<year>2001</year><genre>Sea</genre>");
    assert_eq!((nfo.title.as_str(), nfo.plot.as_str(), nfo.year), ("Fog & Rain <3", "Never closed", Some(2001)));
    assert_eq!(nfo.genres, ["Sea"]);
    assert_eq!(read("<title>No root</title><year>2001</year>").title, "No root");
    assert_eq!(read("<xml><movie><title>Wrapped</title></movie></xml>").title, "Wrapped");
    assert_eq!(read("<movie><title>Kept</title></movie><movie><title>Not a film</title></movie>").title, "Kept");
    assert_eq!(read("<movie><title>Fog <i>and</i> rain</title></movie>").title, "Fog and rain");
}

#[test]
fn entities() {
    let nfo = read("<movie><title>A &amp; B &#39;c&#x27; &eacute; &unknown; &; &#0; &</title></movie>");
    assert_eq!(nfo.title, "A & B 'c' é &unknown; &; &#0; &");
}

#[test]
fn encodings() {
    assert_eq!(parse(b"<movie><title>\xC9t\xE9 \x97 fin</title></movie>").title, "Été — fin");
    let text = "<movie><title>Été</title></movie>";
    let little: Vec<u8> = [0xFF, 0xFE].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect();
    let big: Vec<u8> = [0xFE, 0xFF].into_iter().chain(text.encode_utf16().flat_map(u16::to_be_bytes)).collect();
    assert_eq!(parse(&little).title, "Été");
    assert_eq!(parse(&big).title, "Été");
}

const NOISE: &[u8] = b"<>/&;![]-CDATA movie title\xE9\xC3\"'=";

#[test]
fn any_input_is_accepted() {
    let sample = "<movie a='>'><title>É &amp; <![CDATA[x]]></title><ratings><rating max='é'><value>7</value></ratings>\
        <!-- c --><actor><name>N</name></actor><plot>…</movie><episodedetails></title></";
    let bytes = sample.as_bytes();
    for start in 0..bytes.len() {
        parse(&bytes[start..]);
        parse(&bytes[..start]);
        for odd in [0u8, b'<', b'>', b'&', b'/', 0xFF, 0xC3] {
            let mut changed = bytes.to_vec();
            changed[start] = odd;
            parse(&changed);
        }
    }
    let mut seed = 1u32;
    let noise: Vec<u8> = (0..20_000)
        .map(|_| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            NOISE[(seed >> 16) as usize % NOISE.len()]
        })
        .collect();
    parse(&noise);
    assert_eq!(parse(b""), Nfo::default());
}

#[test]
fn hostile_input_stays_fast() {
    for part in ["<a>", "<a", "<!", "&", "<movie>", "<plot>", "</a>", "<![CDATA["] {
        parse(part.repeat(200_000).as_bytes());
    }
}

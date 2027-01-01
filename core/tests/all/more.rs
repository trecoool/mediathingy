use mediathingy_core::nfo::{parse, More, Nfo};

fn film(inside: &str) -> Nfo {
    parse(format!("<movie>{inside}</movie>").as_bytes())
}

/// Names and roles, as "name=role".
fn cast(inside: &str) -> Vec<String> {
    film(inside).more.cast.iter().map(|a| format!("{}={}", a.name, a.role)).collect()
}

#[test]
fn cast_in_order() {
    let file = "<actor><name>A</name><role>Cook</role></actor><actor><name>B</name></actor>
        <actor><name>A</name><role>Twin</role></actor>";
    assert_eq!(cast(file), ["A=Cook", "B="]);
    let given = "<actor><name>None</name></actor><actor><name>C</name><order>10</order></actor>
        <actor><name>B</name><sortorder>2</sortorder></actor><actor><name>A</name><order>0</order></actor>";
    assert_eq!(cast(given), ["A=", "B=", "C=", "None="]);
}

#[test]
fn crew_is_not_cast() {
    let typed = "<actor><name>A</name><type>Director</type></actor><actor><name>B</name><type>writer</type></actor>
        <actor><name>A</name><role>Cook</role><type>Actor</type></actor>
        <actor><name>C</name><type>GuestStar</type></actor>";
    assert_eq!(cast(typed), ["A=Cook", "C="]);
}

#[test]
fn cast_is_limited() {
    let many: String = (0..80).map(|n| format!("<actor><name>N{n}</name></actor>")).collect();
    assert_eq!(cast(&many).len(), 50);
}

#[test]
fn malformed_actors() {
    let after = "<title>Fog</title><year>2001</year><actor><name>Z</name></actor>";
    for (broken, found) in [
        ("<actor><name>A</name><role>Cook</role>", vec!["A=Cook", "Z="]),
        ("<actor><name>A</name><thumb>t</thumb><actor><name>B</name></actor>", vec!["A=", "B=", "Z="]),
        ("<actor><name>A</name><actor><name>B</name></actor><title>Dr</title></actor>", vec!["A=", "B=", "Z="]),
        ("<actor><name>A<role>Cook</role></actor>", vec!["A=Cook", "Z="]),
        ("<actor><name>A</actor><actor>B</name></actor>", vec!["A=", "Z="]),
        ("<actor><role>Cook</role><title>Dr</title></actor>", vec!["Z="]),
        ("<actor><name></name></actor><actor/><actor>Text</actor>", vec!["Z="]),
        ("<actor>", vec!["Z="]),
        ("</actor><name>Stray</name>", vec!["Z="]),
    ] {
        let text = format!("{broken}{after}");
        assert_eq!(cast(&text), found, "{broken}");
        let nfo = film(&text);
        assert_eq!((nfo.title.as_str(), nfo.year), ("Fog", Some(2001)), "{broken}");
    }
    assert_eq!(parse(b"<movie><title>Fog</title><actor><name>A").more.cast[0].name, "A");
}

#[test]
fn nested_blocks_do_not_leak() {
    let nfo = film(
        "<set><name>Set</name><tagline>S</tagline><imdbid>tt1</imdbid><actor><name>S</name></actor></set>
        <actor><name>A</name><title>Dr</title><imdbid>tt2</imdbid><id>tt3</id><writer>W</writer></actor>
        <actor><name>B</name><imdbid>tt4</imdbid>
        <fileinfo><streamdetails><video><title>T</title><country>C</country><studio>S</studio></video></streamdetails>
        </fileinfo>",
    );
    assert_eq!(nfo.title, "");
    let names: Vec<&str> = nfo.more.cast.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["A", "B"]);
    assert_eq!(More { cast: vec![], ..nfo.more }, More::default());
}

#[test]
fn writers_and_the_rest() {
    let more = film(
        "<writer>B</writer><writer>A</writer><credits>A</credits><credits>C</credits><writer>D</writer>
        <writer>E</writer><writer>F</writer><tagline>Boats &amp; fog</tagline><studio>S1</studio><studio>S1</studio><studio>S2</studio>
        <studio>S3</studio><studio>S4</studio><country>K1</country><country>K2</country><country>K3</country>
        <country>K4</country>",
    )
    .more;
    assert_eq!(more.writers, ["A", "C", "B", "D", "E"]);
    assert_eq!(more.tagline, "Boats & fog");
    assert_eq!(more.studios, ["S1", "S2", "S3"]);
    assert_eq!(more.countries, ["K1", "K2", "K3"]);
}

#[test]
fn imdb_ids() {
    for (text, id) in [
        ("<imdbid>tt0012345</imdbid>", "tt0012345"),
        ("<imdb_id> tt12 </imdb_id>", "tt12"),
        ("<uniqueid type=\"tmdb\">9</uniqueid><uniqueid default='true' type='IMDB'>tt13</uniqueid>", "tt13"),
        ("<id>tt14</id>", "tt14"),
        ("<imdbid>none</imdbid><id>tt15</id>", "tt15"),
        ("<id>12345</id>", ""),
        ("<uniqueid type='tvdb'>tt16</uniqueid>", ""),
        ("<uniqueid>tt17</uniqueid>", ""),
        ("<imdbid>tt</imdbid>", ""),
        ("<imdbid>tt18/../x</imdbid>", ""),
        ("<imdbid>tt1 9</imdbid>", ""),
        ("<imdbid>tt١٢</imdbid>", ""),
        ("<imdbid>12345</imdbid>", ""),
    ] {
        assert_eq!(film(text).more.imdb, id, "{text}");
    }
}

#[test]
fn hostile_actors_stay_fast() {
    for part in ["<actor>", "<actor><name>", "<actor><title>", "<actor><name>A</name></actor>"] {
        parse(part.repeat(100_000).as_bytes());
    }
    parse(format!("{}{}", "<actor>".repeat(100_000), "</actor>".repeat(100_000)).as_bytes());
}

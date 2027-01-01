//! Tags and text of an XML-like file. Accepts anything: what makes no sense is text or skipped.
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum Token<'a> {
    /// `close` = index of the matching closing tag.
    Open {
        name: String,
        attributes: &'a str,
        close: Option<usize>,
    },
    Close(String),
    Text(&'a str),
    /// CDATA: no entities inside.
    Raw(&'a str),
}

/// UTF-8 or UTF-16 by its mark, else UTF-8 with stray bytes read as Windows-1252.
pub fn decode(bytes: &[u8]) -> String {
    let wide = |unit: fn([u8; 2]) -> u16| -> String {
        let units = bytes[2..].as_chunks().0.iter().map(|pair| unit(*pair));
        char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect()
    };
    match bytes {
        [0xFF, 0xFE, ..] => return wide(u16::from_le_bytes),
        [0xFE, 0xFF, ..] => return wide(u16::from_be_bytes),
        _ => {}
    }
    let mut text = String::with_capacity(bytes.len());
    for chunk in bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes).utf8_chunks() {
        text.push_str(chunk.valid());
        text.extend(chunk.invalid().iter().map(|b| windows_1252(*b)));
    }
    text
}

fn windows_1252(byte: u8) -> char {
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}', '\u{90}', '‘',
        '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
    ];
    match byte {
        0x80..=0x9F => HIGH[usize::from(byte - 0x80)],
        _ => char::from(byte),
    }
}

pub fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut found = Vec::new();
    let (mut from, mut at) = (0, 0);
    while let Some(i) = text[at..].find('<').map(|i| at + i) {
        let Some((token, end)) = tag(&text[i..]) else {
            at = i + 1;
            continue;
        };
        if from < i {
            found.push(Token::Text(&text[from..i]));
        }
        found.extend(token);
        at = i + end;
        from = at;
    }
    if from < text.len() {
        found.push(Token::Text(&text[from..]));
    }
    pair(&mut found);
    found
}

/// Token at the start of `text` (none for a comment or an empty tag) and its length.
fn tag(text: &str) -> Option<(Option<Token<'_>>, usize)> {
    let until = |start: usize, end: &str| match text[start..].find(end) {
        Some(i) => (start + i, start + i + end.len()),
        None => (text.len(), text.len()),
    };
    if text.starts_with("<![CDATA[") {
        let (stop, end) = until(9, "]]>");
        return Some((Some(Token::Raw(&text[9..stop])), end));
    }
    if text.starts_with("<!--") {
        return Some((None, until(4, "-->").1));
    }
    if text.starts_with("<!") || text.starts_with("<?") {
        return Some((None, until(2, ">").1));
    }
    let closing = text.starts_with("</");
    let body = &text[if closing { 2 } else { 1 }..];
    if !body.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let stop = body.find(['<', '>']).filter(|i| body[*i..].starts_with('>'))?;
    let end = text.len() - body.len() + stop + 1;
    let inside = &body[..stop];
    let word = inside.find(|c: char| !(c.is_ascii_alphanumeric() || "_-:".contains(c))).unwrap_or(stop);
    let (name, attributes) = (inside[..word].to_ascii_lowercase(), &inside[word..]);
    let token = if closing {
        Some(Token::Close(name))
    } else if attributes.ends_with('/') {
        None
    } else {
        Some(Token::Open { name, attributes, close: None })
    };
    Some((token, end))
}

/// Links each closing tag to the last open one of the same name.
fn pair(tokens: &mut [Token]) {
    let mut open: HashMap<String, Vec<usize>> = HashMap::new();
    for i in 0..tokens.len() {
        let opened = match &tokens[i] {
            Token::Open { name, .. } => {
                open.entry(name.clone()).or_default().push(i);
                None
            }
            Token::Close(name) => open.get_mut(name).and_then(Vec::pop),
            _ => None,
        };
        let Some(opened) = opened else { continue };
        if let Token::Open { close, .. } = &mut tokens[opened] {
            *close = Some(i);
        }
    }
}

/// Text of a run of tokens, tags left out.
pub fn plain(tokens: &[Token]) -> String {
    let mut text = String::new();
    for token in tokens {
        match token {
            Token::Text(part) => unescape(part, &mut text),
            Token::Raw(part) => text.push_str(part),
            _ => {}
        }
    }
    text.trim().to_string()
}

pub fn attribute<'a>(attributes: &'a str, name: &str) -> Option<&'a str> {
    let mut rest = attributes;
    while let Some((key, after)) = rest.split_once('=') {
        let after = after.trim_start();
        let quote = after.chars().next().filter(|c| *c == '"' || *c == '\'')?;
        let (value, next) = after[1..].split_once(quote)?;
        if key.trim().eq_ignore_ascii_case(name) {
            return Some(value);
        }
        rest = next;
    }
    None
}

fn unescape(mut text: &str, out: &mut String) {
    while let Some(i) = text.find('&') {
        out.push_str(&text[..i]);
        text = &text[i..];
        let name = text[1..].char_indices().take(10).find(|(_, c)| *c == ';').map(|(end, _)| &text[1..=end]);
        match name.and_then(|n| Some((n, entity(n)?))) {
            Some((name, c)) => {
                out.push(c);
                text = &text[name.len() + 2..];
            }
            None => {
                out.push('&');
                text = &text[1..];
            }
        }
    }
    out.push_str(text);
}

fn entity(name: &str) -> Option<char> {
    if let Some(code) = name.strip_prefix('#') {
        let code = match code.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => code.parse().ok()?,
        };
        return char::from_u32(code).filter(|c| *c != '\0');
    }
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => '\u{a0}',
        "hellip" => '…',
        "ndash" => '–',
        "mdash" => '—',
        "lsquo" => '‘',
        "rsquo" => '’',
        "ldquo" => '“',
        "rdquo" => '”',
        "eacute" => 'é',
        "egrave" => 'è',
        "ecirc" => 'ê',
        "agrave" => 'à',
        "ccedil" => 'ç',
        "ocirc" => 'ô',
        "uuml" => 'ü',
        "ouml" => 'ö',
        "auml" => 'ä',
        _ => return None,
    })
}

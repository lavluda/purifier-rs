//! A forgiving HTML tokenizer. It drops comments, declarations, attributes and the content of `script` and `style`.

use crate::entities::ENTITIES;

#[derive(Debug, PartialEq, Eq)]
pub enum Token {
    Text(String),
    Start(String),
    End(String),
}

pub fn tokenize(input: &str) -> Vec<Token> {
    let input = input.replace("\r\n", "\n").replace('\r', "\n");
    let input: String = input
        .chars()
        .filter(|&character| is_kept(character))
        .collect();
    let mut tokens = Vec::new();
    let mut text = String::new();
    let mut rest = input.as_str();
    // Searching for `]]>` at every `<![CDATA[` would make hostile input slow.
    let last_cdata_end = input.rfind("]]>").map_or(usize::MAX, |at| input.len() - at);

    while let Some(at) = rest.find('<') {
        text.push_str(&rest[..at]);
        rest = &rest[at..];
        let after = &rest[1..];

        if let Some(comment) = after.strip_prefix("!--") {
            rest = comment.find("-->").map_or("", |end| &comment[end + 3..]);
        } else if let Some(data) = after
            .strip_prefix("![CDATA[")
            .filter(|data| data.len() >= last_cdata_end)
        {
            let end = data.find("]]>").unwrap_or(data.len());
            flush(&mut text, &mut tokens);
            tokens.push(Token::Text(data[..end].to_owned()));
            rest = &data[end + 3..];
        } else if after.is_empty() {
            rest = "";
        } else if after.starts_with('!') {
            rest = after.find('>').map_or("", |end| &after[end + 1..]);
        } else {
            let (closing, name_on) = after
                .strip_prefix('/')
                .map_or((false, after), |name| (true, name));
            if !name_on.starts_with(|character: char| character.is_ascii_alphabetic()) {
                if !closing {
                    text.push('<');
                }
                rest = name_on;
                continue;
            }
            let length = name_on
                .find(|character: char| {
                    character.is_ascii_whitespace() || matches!(character, '/' | '>')
                })
                .unwrap_or(name_on.len());
            let name = name_on[..length].to_ascii_lowercase();
            let attributes = &name_on[length..];
            rest = after_tag(attributes);
            let self_closing = attributes[..attributes.len() - rest.len()].ends_with("/>");
            flush(&mut text, &mut tokens);
            if !closing && matches!(name.as_str(), "script" | "style") {
                rest = after_raw_text(rest, &name);
            } else if closing {
                tokens.push(Token::End(name));
            } else {
                tokens.push(Token::Start(name.clone()));
                if self_closing {
                    tokens.push(Token::End(name));
                }
            }
        }
    }
    text.push_str(rest);
    flush(&mut text, &mut tokens);

    tokens
}

fn flush(text: &mut String, tokens: &mut Vec<Token>) {
    if !text.is_empty() {
        tokens.push(Token::Text(decode(text)));
        text.clear();
    }
}

fn is_kept(character: char) -> bool {
    !matches!(character, '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{7f}' | '\u{fffe}' | '\u{ffff}')
}

/// Replaces entities. An unknown name stays as text, and a number that is not a valid character is dropped.
fn decode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        let length = rest
            .find(|character: char| !character.is_ascii_alphanumeric() && character != '#')
            .unwrap_or(rest.len());
        let name = &rest[..length];
        let number = name
            .strip_prefix('#')
            .map(|number| match number.strip_prefix(['x', 'X']) {
                Some(hex) => (hex, 16),
                None => (number, 10),
            });
        match number {
            _ if !rest[length..].starts_with(';') => out.push('&'),
            Some((digits, radix))
                if !digits.is_empty() && digits.chars().all(|digit| digit.is_digit(radix)) =>
            {
                let code = u32::from_str_radix(digits, radix).ok();
                out.extend(
                    code.and_then(char::from_u32)
                        .filter(|&character| is_kept(character)),
                );
                rest = &rest[length + 1..];
            }
            _ => match ENTITIES.binary_search_by_key(&name, |entity| entity.0) {
                Ok(index) => {
                    out.push(ENTITIES[index].1);
                    rest = &rest[length + 1..];
                }
                Err(_) => out.push('&'),
            },
        }
    }
    out.push_str(rest);

    out
}

/// The input after the `>` that ends a tag. A `>` in a quoted attribute value does not end it. An unfinished tag
/// takes the rest of the input.
fn after_tag(attributes: &str) -> &str {
    let mut quote = None;
    let mut previous = ' ';
    for (index, character) in attributes.char_indices() {
        match quote {
            Some(open) if character == open => quote = None,
            Some(_) => {}
            None if character == '>' => return &attributes[index + 1..],
            None if matches!(character, '"' | '\'') && previous == '=' => quote = Some(character),
            None => {}
        }
        if !character.is_ascii_whitespace() {
            previous = character;
        }
    }
    ""
}

fn after_raw_text<'a>(content: &'a str, name: &str) -> &'a str {
    content
        .match_indices("</")
        .map(|(at, _)| &content[at + 2..])
        .find(|rest| {
            rest.get(..name.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(name))
        })
        .map_or("", |rest| after_tag(&rest[name.len()..]))
}

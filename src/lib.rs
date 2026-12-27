#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod entities;
mod tokens;
mod tree;

use tokens::{Token, tokenize};

/// Remove all markup and escape the text, like HTMLPurifier with `HTML.Allowed` set to an empty string.
#[must_use]
pub fn strip_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for token in tokenize(input) {
        if let Token::Text(text) = token {
            escape_into(&text, &mut out);
        }
    }
    out
}

/// [`strip_html`] for every value of a JSON document, like `clean()` of `mews/purifier` with an array. Keys stay as they
/// are. As in PHP, numbers and booleans become strings, and `null` becomes an empty string.
#[cfg(feature = "json")]
#[must_use]
pub fn strip_json(value: &serde_json::Value) -> serde_json::Value {
    use serde_json::Value;

    match value {
        Value::Null | Value::Bool(false) => Value::String(String::new()),
        Value::Bool(true) => Value::String("1".to_owned()),
        Value::Number(number) => Value::String(php_number(number)),
        Value::String(text) => Value::String(strip_html(text)),
        Value::Array(items) => Value::Array(items.iter().map(strip_json).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, item)| (key.clone(), strip_json(item)))
                .collect(),
        ),
    }
}

/// PHP writes a float with at most 14 digits, and a whole one without a point. An integer that needs more than 64 bits with its sign is a float.
#[cfg(feature = "json")]
fn php_number(number: &serde_json::Number) -> String {
    let Some(value) = number.as_f64().filter(|_| !number.is_i64()) else {
        return number.to_string();
    };
    let text = format!("{value:.13e}");
    let (digits, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    match exponent.parse::<i16>().unwrap_or(0) {
        exponent @ -4..=13 => {
            let text = format!("{value:.*}", usize::from((13 - exponent).unsigned_abs()));
            match text.split_once('.') {
                Some(_) => text.trim_end_matches('0').trim_end_matches('.').to_owned(),
                None => text,
            }
        }
        exponent => {
            let digits = digits.trim_end_matches('0');
            let zero = if digits.ends_with('.') { "0" } else { "" };
            format!("{digits}{zero}E{exponent:+}")
        }
    }
}

/// Keep `b`, `i`, `ol`, `ul`, `li`, `p` and `br` without attributes, remove other markup and repair the nesting, like
/// HTMLPurifier with `HTML.Allowed` set to `b,i,ol,li,p,br,ul`.
#[must_use]
pub fn basic_html(input: &str) -> String {
    tree::render(tokenize(input))
}

/// Every byte of input text leaves through here, so the only markup in an output is what `tree` writes itself.
fn escape_into(text: &str, out: &mut String) {
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            other => out.push(other),
        }
    }
}

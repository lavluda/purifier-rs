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
        Value::Number(number) => Value::String(number.to_string()),
        Value::String(text) => Value::String(strip_html(text)),
        Value::Array(items) => Value::Array(items.iter().map(strip_json).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, item)| (key.clone(), strip_json(item)))
                .collect(),
        ),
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

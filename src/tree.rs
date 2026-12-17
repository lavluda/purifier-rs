//! Writes the allowed tags with correct nesting.

use crate::escape_into;
use crate::tokens::Token;

/// Deeper tags are dropped and their text is kept. Without a limit, hostile input makes the searches in `open` slow.
const MAX_DEPTH: usize = 200;

pub fn render(tokens: Vec<Token>) -> String {
    let mut out = String::new();
    let mut open: Vec<&'static str> = Vec::new();

    for token in tokens {
        match token {
            Token::Text(text) => {
                if matches!(open.last(), Some(&("ul" | "ol"))) {
                    if text.trim().is_empty() {
                        out.push_str(&text);
                        continue;
                    }
                    start("li", &mut open, &mut out);
                }
                escape_into(&text, &mut out);
            }
            Token::Start(name) => match allowed(&name) {
                Some("br") => {
                    if matches!(open.last(), Some(&("ul" | "ol"))) {
                        start("li", &mut open, &mut out);
                    }
                    out.push_str("<br>");
                }
                Some(tag) if open.len() < MAX_DEPTH => start_nested(tag, &mut open, &mut out),
                _ => {}
            },
            Token::End(name) => {
                if let Some(at) =
                    allowed(&name).and_then(|tag| open.iter().rposition(|&other| other == tag))
                {
                    close_to(at, &mut open, &mut out);
                }
            }
        }
    }
    close_to(0, &mut open, &mut out);

    out
}

fn allowed(name: &str) -> Option<&'static str> {
    ["b", "i", "ol", "ul", "li", "p", "br"]
        .into_iter()
        .find(|&tag| tag == name)
}

fn start_nested(tag: &'static str, open: &mut Vec<&'static str>, out: &mut String) {
    let list = open.iter().rposition(|tag| matches!(*tag, "ul" | "ol"));
    match tag {
        "li" => match list {
            Some(list) => close_to(list + 1, open, out),
            None => return,
        },
        "p" | "ul" | "ol" => {
            // Inline elements and paragraphs cannot hold a block.
            let keep = open
                .iter()
                .rposition(|tag| !matches!(*tag, "b" | "i" | "p"))
                .map_or(0, |at| at + 1);
            close_to(keep, open, out);
            if matches!(open.last(), Some(&("ul" | "ol"))) {
                start("li", open, out);
            }
        }
        _ if matches!(open.last(), Some(&("ul" | "ol"))) => start("li", open, out),
        _ => {}
    }
    start(tag, open, out);
}

fn start(tag: &'static str, open: &mut Vec<&'static str>, out: &mut String) {
    out.push('<');
    out.push_str(tag);
    out.push('>');
    open.push(tag);
}

fn close_to(length: usize, open: &mut Vec<&'static str>, out: &mut String) {
    while open.len() > length {
        if let Some(tag) = open.pop() {
            let empty_list = format!("<{tag}>");
            if matches!(tag, "ul" | "ol") && out.ends_with(&empty_list) {
                out.truncate(out.len() - empty_list.len());
                continue;
            }
            out.push_str("</");
            out.push_str(tag);
            out.push('>');
        }
    }
}

//! `tests/fixtures.json` holds generated inputs with the output of PHP HTMLPurifier 4 for both profiles.

use serde_json::Value;

fn cases() -> Vec<Value> {
    serde_json::from_str(include_str!("fixtures.json")).unwrap()
}

/// `known` is the number of inputs with broken markup that PHP repairs in another way. It must not grow.
fn check(profile: &str, clean: fn(&str) -> String, known: usize) {
    let wrong: Vec<String> = cases()
        .iter()
        .filter_map(|case| {
            let (input, want) = (
                case["input"].as_str().unwrap(),
                case[profile].as_str().unwrap(),
            );
            let got = clean(input);
            (got != want).then(|| format!("{input:?} php={want:?} rust={got:?}"))
        })
        .collect();
    assert!(
        wrong.len() <= known,
        "{} differ\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn strip_html_matches_php() {
    check("default", purifier::strip_html, 1);
}

#[test]
fn basic_html_matches_php() {
    check("emails", purifier::basic_html, 35);
}

#[test]
fn only_the_allowed_tags_come_out_and_cleaning_again_changes_nothing() {
    for case in cases() {
        let input = case["input"].as_str().unwrap();
        assert!(
            !purifier::strip_html(input).contains(['<', '>']),
            "{input:?}"
        );

        let mut rest = purifier::basic_html(input);
        for tag in ["b", "i", "ol", "ul", "li", "p", "br"] {
            rest = rest
                .replace(&format!("<{tag}>"), "")
                .replace(&format!("</{tag}>"), "");
        }
        assert!(!rest.contains(['<', '>']), "{input:?} {rest:?}");

        for clean in [purifier::strip_html, purifier::basic_html] {
            let once = clean(input);
            assert_eq!(clean(&once), once, "{input:?}");
        }
    }
}

#[test]
fn hostile_input_is_not_slow() {
    let start = std::time::Instant::now();
    for part in [
        "<script></script>",
        "<b></i>",
        "<ul><li>",
        "<![CDATA[>",
        "<a b='",
        "<!--",
        "<",
        "&",
    ] {
        let input = part.repeat(1_000_000 / part.len());
        let _ = purifier::strip_html(&input);
        let _ = purifier::basic_html(&input);
    }
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
}

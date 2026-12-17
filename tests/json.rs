#![cfg(feature = "json")]

use serde_json::json;

#[test]
fn strip_json_cleans_nested_values_and_makes_strings_like_php() {
    assert_eq!(
        purifier::strip_json(
            &json!({ "a": "<b>x</b> & y", "b": [1, true, false, null], "c": { "<d>": "<script>z</script>" } })
        ),
        json!({ "a": "x &amp; y", "b": ["1", "1", "", ""], "c": { "<d>": "" } })
    );
}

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

/// The strings are the output of PHP 8.4.
#[test]
fn strip_json_writes_numbers_like_php() {
    for (json, php) in [
        ("10.0", "10"),
        ("-0.0", "-0"),
        ("1.50", "1.5"),
        ("0.30000000000000004", "0.3"),
        ("3.141592653589793", "3.1415926535898"),
        ("0.0001", "0.0001"),
        ("0.00001", "1.0E-5"),
        ("10000000000000.0", "10000000000000"),
        ("99999999999999.96", "1.0E+14"),
        ("123456789012345.0", "1.2345678901234E+14"),
        ("-2.5e300", "-2.5E+300"),
        ("9223372036854775807", "9223372036854775807"),
        ("-9223372036854775808", "-9223372036854775808"),
        ("18446744073709551615", "1.844674407371E+19"),
    ] {
        let value = serde_json::from_str(json).unwrap();
        assert_eq!(purifier::strip_json(&value), json!(php), "{json}");
    }
}

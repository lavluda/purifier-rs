# purifier-rs

Clean user HTML in Rust like two common profiles of PHP
[HTMLPurifier](https://github.com/ezyang/htmlpurifier). No dependencies by default.

Use it when a Rust program must store or show the same text as a PHP program that
calls HTMLPurifier, or `clean()` of `mews/purifier`.

```toml
[dependencies]
purifier-rs = { git = "https://github.com/lavluda/purifier-rs", tag = "v0.2.0" }
```

```rust
// HTML.Allowed = ''
assert_eq!(purifier::strip_html("<b>5 < 6</b><script>x</script>"), "5 &lt; 6");

// HTML.Allowed = 'b,i,ol,li,p,br,ul'
assert_eq!(purifier::basic_html("<p onclick=x>Hi <b>you</p>"), "<p>Hi <b>you</b></p>");
```

With the `json` feature, `purifier::strip_json` cleans every value of a
`serde_json::Value`, like `clean($request->all())` in PHP.

The output is HTML. Do not escape it again, and do not put it in an attribute
without quotes: like HTMLPurifier, it leaves `"` and `'` as they are.

## Compared with PHP

The tests hold about 1,900 generated inputs with the output of the real
HTMLPurifier, most of them broken on purpose. `strip_html` gives the same output for
all except 1, and `basic_html` for all except 35. Those inputs have tags in a wrong
order or an unclosed `<style>`, and PHP repairs them in another way.

## Not supported

- Other lists of allowed tags, attributes, links, images and CSS
- The other HTMLPurifier options, such as `AutoFormat`

For those, use [ammonia](https://crates.io/crates/ammonia). This is not an official
HTMLPurifier project and it has had no security audit.

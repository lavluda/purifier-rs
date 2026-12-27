# purifier-rs

[![CI](https://github.com/lavluda/purifier-rs/actions/workflows/test.yml/badge.svg?branch=main)](https://github.com/lavluda/purifier-rs/actions/workflows/test.yml)
[![Version](https://img.shields.io/github/v/tag/lavluda/purifier-rs?label=version&sort=semver)](https://github.com/lavluda/purifier-rs/tags)
[![Rust version](https://img.shields.io/badge/rust-1.85%2B-orange)](https://github.com/lavluda/purifier-rs/blob/main/Cargo.toml)
[![License](https://img.shields.io/github/license/lavluda/purifier-rs)](https://github.com/lavluda/purifier-rs/blob/main/LICENSE)
[![Dependencies](https://deps.rs/repo/github/lavluda/purifier-rs/status.svg)](https://deps.rs/repo/github/lavluda/purifier-rs)
[![Open issues](https://img.shields.io/github/issues/lavluda/purifier-rs)](https://github.com/lavluda/purifier-rs/issues)

**Clean user HTML in Rust like two common PHP HTMLPurifier profiles.**

[Install](#install) · [Quick start](#quick-start) · [Compared with PHP](#compared-with-php) · [Not supported](#not-supported) · [License](#license)

Follows two common profiles of [HTMLPurifier](https://github.com/ezyang/htmlpurifier):
no HTML at all, and basic text formatting. No dependencies by default.

Use it when a Rust program must store or show the same text as a PHP program that
calls HTMLPurifier, or `clean()` of `mews/purifier`.

## Install

```toml
[dependencies]
purifier-rs = { git = "https://github.com/lavluda/purifier-rs", tag = "v0.2.0" }
```

Requires Rust 1.85 or later.

## Quick start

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

The inputs do not cover two rare differences in plain text: PHP removes the characters
U+0080 to U+009F and a `&#` without a number, and this library keeps them.

## Not supported

- Other lists of allowed tags, attributes, links, images and CSS
- The other HTMLPurifier options, such as `AutoFormat`

For those, use [ammonia](https://crates.io/crates/ammonia). This is not an official
HTMLPurifier project and it has had no security audit.

## Contributing

Bug reports and pull requests are welcome. For a large change, please
[open an issue](https://github.com/lavluda/purifier-rs/issues) first. Run `cargo test` before you send a pull request.

## License

[MIT](https://github.com/lavluda/purifier-rs/blob/main/LICENSE)

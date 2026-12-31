//! Checks that every page renders the same as with the other libraries.

use hypertext_bench::App;
use shared::golden;

/// Escapes the `"` in text, which hypertext leaves as it is outside of attributes.
///
/// A `>` in an attribute is escaped, so the first one after a `<` is the end of the tag.
fn normal(html: String) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            '"' if !in_tag => {
                out.push_str("&quot;");
                continue;
            }
            _ => {}
        }
        out.push(c);
    }
    out
}

#[test]
fn pages_render_what_golden_says() {
    golden::check::<App>(normal);
}

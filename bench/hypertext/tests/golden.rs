//! Checks that every page renders the same as with the other libraries.

use hypertext_bench::App;
use shared::golden;

/// Moves the `class` of an element that starts with an `id` to the front.
///
/// A template has to have the `#id` before the classes, and the other libraries always write
/// it after them.
fn class_first(tag: &str) -> Option<String> {
    let (name, rest) = tag.split_once(" id=\"")?;
    let (id, rest) = rest.split_once("\" class=\"")?;
    let (class, rest) = rest.split_once('"')?;
    let adjacent = !name.contains(' ') && !id.contains('"');
    adjacent.then(|| format!("{name} class=\"{class}\" id=\"{id}\"{rest}"))
}

/// Writes a page the way the other libraries do.
///
/// A `>` in an attribute is escaped, so the first one after a `<` is the end of the tag.
fn normal(html: String) -> String {
    let mut out = String::with_capacity(html.len());
    for part in html.split_inclusive('>') {
        let (text, tag) = part.split_at(part.find('<').unwrap_or(part.len()));
        // hypertext only escapes a `"` in attributes.
        out.push_str(&text.replace('"', "&quot;"));
        match class_first(tag) {
            Some(tag) => out.push_str(&tag),
            None => out.push_str(tag),
        }
    }
    out
}

#[test]
fn pages_render_what_golden_says() {
    golden::check::<App>(normal);
}

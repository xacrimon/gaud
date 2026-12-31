//! Checks that every page still renders what it did when `golden.txt` was written.

use gaud_bench::App;
use gaud_bench::routes::show;
use shared::data::Universe;
use shared::run::Library;
use shared::{Who, golden, pages};
use std::collections::HashSet;

#[test]
fn pages_render_what_they_did_before() {
    golden::check::<App>(|html| html);
}

#[test]
fn pages_render_the_same_twice() {
    let universe = Universe::new();
    for page in pages() {
        let mut app = App::new(page.who.app(&universe));
        let first = show(&app, &page).render();
        app.scope.reset();
        let html = show(&app, &page);
        assert_eq!(html.render(), first, "{} after a reset", page.name);
        assert_eq!(html.render(), first, "{} rendered again", page.name);
    }
}

#[test]
fn names_are_unique() {
    let mut seen = HashSet::new();
    for page in pages() {
        assert!(seen.insert(page.name), "two pages are named {}", page.name);
    }
    assert!(Who::ALL.len() == 4);
}

const VOID: [&str; 6] = ["meta", "link", "input", "img", "br", "hr"];

/// Returns the first tag that doesn't close what was opened last.
fn unbalanced(html: &str) -> Option<String> {
    let mut open: Vec<&str> = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        rest = &rest[start + 1..];
        let end = rest.find('>')?;
        let tag = &rest[..end];
        // A `>` inside of an attribute is escaped, so this is the end of the tag.
        rest = &rest[end + 1..];
        let name = tag
            .trim_start_matches('/')
            .split([' ', '\n'])
            .next()
            .unwrap();
        if tag.starts_with('!') || VOID.contains(&name) {
            continue;
        }
        if tag.starts_with('/') {
            if open.pop() != Some(name) {
                return Some(format!("</{name}> with {open:?} open"));
            }
        } else {
            open.push(name);
        }
    }
    (!open.is_empty()).then(|| format!("{open:?} left open"))
}

#[test]
fn pages_are_well_formed() {
    for (page, html) in golden::rendered::<App>() {
        assert_eq!(unbalanced(&html), None, "{}", page.name);
        assert!(!html.is_empty(), "{} is empty", page.name);
    }
}

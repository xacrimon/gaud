//! Checks that every page still renders what it did when `golden.txt` was written.

use gaud::{Buffer, Render};
use gaud_bench::data::Universe;
use gaud_bench::{Page, Who};
use std::collections::HashSet;
use std::fmt::Write;

const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/golden.txt");
/// Set this to write `golden.txt` instead of comparing with it.
const BLESS: &str = "GAUD_BENCH_BLESS";

fn fnv(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in bytes {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn rendered() -> Vec<(Page, String)> {
    let universe = Universe::new();
    gaud_bench::pages()
        .into_iter()
        .map(|page| {
            let app = page.who.app(&universe);
            let mut buf = Buffer::new();
            page.build(&app).render_to(&mut buf);
            (page, buf.into_string())
        })
        .collect()
}

#[test]
fn pages_render_what_they_did_before() {
    let mut now = String::new();
    for (page, html) in rendered() {
        writeln!(
            now,
            "{} {} {:016x}",
            page.name,
            html.len(),
            fnv(html.as_bytes())
        )
        .unwrap();
    }

    if std::env::var_os(BLESS).is_some() {
        std::fs::write(GOLDEN, now).unwrap();
        return;
    }

    let before = std::fs::read_to_string(GOLDEN).unwrap_or_default();
    let changed: Vec<&str> = now
        .lines()
        .filter(|line| !before.lines().any(|kept| kept == *line))
        .map(|line| line.split(' ').next().unwrap())
        .collect();
    let gone = before.lines().count() + changed.len() - now.lines().count();
    assert!(
        changed.is_empty() && before.lines().count() == now.lines().count(),
        "{} pages render differently than in bench/golden.txt, or are new: {}. {gone} pages of \
         golden.txt are gone. To see what changed, dump the pages before and after the change \
         with `cargo run --release -p gaud_bench -- --dump <dir>` and diff the two directories. \
         If the change is intended, run the test with {BLESS}=1 to write golden.txt again.",
        changed.len(),
        changed.join(", "),
    );
}

#[test]
fn pages_render_the_same_twice() {
    let universe = Universe::new();
    for page in gaud_bench::pages() {
        let mut app = page.who.app(&universe);
        let first = page.build(&app).render();
        app.scope.reset();
        let html = page.build(&app);
        assert_eq!(html.render(), first, "{} after a reset", page.name);
        assert_eq!(html.render(), first, "{} rendered again", page.name);
    }
}

#[test]
fn names_are_unique() {
    let mut seen = HashSet::new();
    for page in gaud_bench::pages() {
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
    for (page, html) in rendered() {
        assert_eq!(unbalanced(&html), None, "{}", page.name);
        assert!(!html.is_empty(), "{} is empty", page.name);
    }
}

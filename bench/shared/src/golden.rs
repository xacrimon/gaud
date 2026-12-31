//! Checks that a library renders the pages the way `bench/golden.txt` says.
//!
//! That's what makes the numbers comparable, as every library has to come
//! up with the same bytes.

use crate::data::Universe;
use crate::run::Library;
use crate::{Page, pages};
use std::fmt::Write;

const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../golden.txt");
/// Set this to write `golden.txt` instead of comparing with it.
const BLESS: &str = "GAUD_BENCH_BLESS";

fn fnv(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in bytes {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// Returns every page with what the library renders for it.
pub fn rendered<L: Library>() -> Vec<(Page, String)> {
    let universe = Universe::new();
    pages()
        .into_iter()
        .map(|page| {
            let html = L::new(page.who.app(&universe)).render(&page, String::new());
            (page, html)
        })
        .collect()
}

/// Compares the pages with `golden.txt`, after `normal` has been applied to them.
///
/// # Panics
///
/// Panics if any page is different.
pub fn check<L: Library>(normal: fn(String) -> String) {
    let mut now = String::new();
    for (page, html) in rendered::<L>() {
        let html = normal(html);
        let hash = fnv(html.as_bytes());
        writeln!(now, "{} {} {hash:016x}", page.name, html.len()).unwrap();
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
         with `cargo run --release -p <crate> -- --dump <dir>` and diff the two directories. \
         If the change is intended, run the test of gaud_bench with {BLESS}=1 to write \
         golden.txt again.",
        changed.len(),
        changed.join(", "),
    );
}

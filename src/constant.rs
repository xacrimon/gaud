//! Joins the constants of a template with the markup around them, which
//! happens while the template is compiled.
//!
//! The compiler runs this in an interpreter that's slow for every step it
//! takes, and a constant is joined everywhere it's used. So this only ever
//! copies whole strings, and what has to be escaped was by [`escaped!`].
//!
//! [`escaped!`]: crate::escaped

use crate::{Buffer, Render, Text};
use core::str;

/// Text that was escaped when it was compiled, which is what the constants
/// are that a template takes as `<NAME>`.
///
/// It's made by [`escaped!`](crate::escaped).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Escaped(&'static str);

impl Render for Escaped {
    #[inline]
    fn render_to(&self, buf: &mut Buffer) {
        buf.push_unescaped(self.0);
    }
}

impl Text for Escaped {}

/// Makes an [`Escaped`] of what `escaped!` has escaped.
pub const fn escaped(html: &'static str) -> Escaped {
    Escaped(html)
}

/// Returns the markup of the constant that a `<NAME>` is for.
pub const fn escaped_str(constant: Escaped) -> &'static str {
    constant.0
}

/// Returns how many bytes `parts` are once they're joined.
pub const fn joined_len(parts: &[&str]) -> usize {
    let mut len = 0;
    let mut i = 0;
    while i < parts.len() {
        len += parts[i].len();
        i += 1;
    }
    len
}

/// Joins `parts`, where `N` has to be their [`joined_len`].
pub const fn join<const N: usize>(parts: &[&str]) -> [u8; N] {
    let mut out = [0; N];
    let mut rest: &mut [u8] = &mut out;
    let mut i = 0;
    while i < parts.len() {
        let (start, after) = rest.split_at_mut(parts[i].len());
        start.copy_from_slice(parts[i].as_bytes());
        rest = after;
        i += 1;
    }
    assert!(rest.is_empty());
    out
}

/// Returns what [`join`] made as a string.
#[inline(always)]
pub const fn joined_str(joined: &[u8]) -> &str {
    // SAFETY: These are whole strings after each other. This isn't checked, as
    // that would be the interpreter going over every byte.
    unsafe { str::from_utf8_unchecked(joined) }
}

//! Joins the constants of a template with the markup around them, which
//! happens while the template is compiled.
//!
//! The compiler runs this in an interpreter that's slow for every step it
//! takes, so the bytes are copied a slice at a time and nothing is called
//! for each of them.

use core::str;

/// A piece of what [`join`] puts together.
#[derive(Clone, Copy)]
pub enum Part {
    /// Markup, which is kept as it is.
    Html(&'static str),
    /// The value of a `<CONSTANT>`, which is escaped.
    Text(&'static str),
}

/// Returns how many bytes `parts` are once they're joined.
pub const fn joined_len(parts: &[Part]) -> usize {
    let mut len = 0;
    let mut i = 0;
    while i < parts.len() {
        match parts[i] {
            Part::Html(html) => len += html.len(),
            Part::Text(text) => {
                let mut text = text.as_bytes();
                len += text.len();
                while let [byte, rest @ ..] = text {
                    text = rest;
                    // What the entity is longer than the byte it's for.
                    len += match *byte {
                        b'&' => 4,
                        b'<' | b'>' => 3,
                        b'"' => 5,
                        _ => 0,
                    };
                }
            }
        }
        i += 1;
    }
    len
}

/// Joins `parts`, where `N` has to be their [`joined_len`].
pub const fn join<const N: usize>(parts: &[Part]) -> [u8; N] {
    /// Copies `bytes` to the start of `out` and returns what's after them.
    const fn put<'a>(out: &'a mut [u8], bytes: &[u8]) -> &'a mut [u8] {
        let (start, rest) = out.split_at_mut(bytes.len());
        start.copy_from_slice(bytes);
        rest
    }

    // If the parts are as long together as they are joined, nothing in them
    // is escaped and they don't have to be gone through again to find out.
    let mut unescaped = 0;
    let mut i = 0;
    while i < parts.len() {
        let (Part::Html(part) | Part::Text(part)) = parts[i];
        unescaped += part.len();
        i += 1;
    }

    let mut out = [0; N];
    let mut rest: &mut [u8] = &mut out;
    let mut i = 0;
    while i < parts.len() {
        match parts[i] {
            Part::Html(html) => rest = put(rest, html.as_bytes()),
            Part::Text(text) if unescaped == N => rest = put(rest, text.as_bytes()),
            Part::Text(text) => {
                let text = text.as_bytes();
                let mut start = 0;
                let mut j = 0;
                while j < text.len() {
                    let entity: &[u8] = match text[j] {
                        b'&' => b"&amp;",
                        b'<' => b"&lt;",
                        b'>' => b"&gt;",
                        b'"' => b"&quot;",
                        _ => {
                            j += 1;
                            continue;
                        }
                    };
                    rest = put(rest, text.split_at(j).0.split_at(start).1);
                    rest = put(rest, entity);
                    j += 1;
                    start = j;
                }
                rest = put(rest, text.split_at(start).1);
            }
        }
        i += 1;
    }
    assert!(rest.is_empty());
    out
}

/// Returns what [`join`] made as a string.
#[inline(always)]
pub const fn joined_str(joined: &[u8]) -> &str {
    // SAFETY: The parts were strings, and they're only cut next to ASCII
    // bytes with ASCII put in between. This isn't checked, as that would be
    // the interpreter going over every byte again.
    unsafe { str::from_utf8_unchecked(joined) }
}

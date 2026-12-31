//! Joins the constants of a template with the markup around them, which
//! happens while the template is compiled.

use core::str;

/// A piece of what [`join`] puts together.
#[derive(Clone, Copy)]
pub enum Part {
    /// Markup, which is kept as it is.
    Html(&'static str),
    /// The value of a `<CONSTANT>`, which is escaped.
    Text(&'static str),
}

const fn entity(byte: u8) -> Option<&'static [u8]> {
    match byte {
        b'&' => Some(b"&amp;"),
        b'<' => Some(b"&lt;"),
        b'>' => Some(b"&gt;"),
        b'"' => Some(b"&quot;"),
        _ => None,
    }
}

/// Returns how many bytes `parts` are once they're joined.
pub const fn joined_len(parts: &[Part]) -> usize {
    let mut len = 0;
    let mut i = 0;
    while i < parts.len() {
        match parts[i] {
            Part::Html(html) => len += html.len(),
            Part::Text(text) => {
                let text = text.as_bytes();
                let mut j = 0;
                while j < text.len() {
                    len += match entity(text[j]) {
                        Some(entity) => entity.len(),
                        None => 1,
                    };
                    j += 1;
                }
            }
        }
        i += 1;
    }
    len
}

/// Joins `parts`, where `N` has to be their [`joined_len`].
pub const fn join<const N: usize>(parts: &[Part]) -> [u8; N] {
    const fn copy<const N: usize>(mut out: [u8; N], mut at: usize, bytes: &[u8]) -> [u8; N] {
        let mut i = 0;
        while i < bytes.len() {
            out[at] = bytes[i];
            at += 1;
            i += 1;
        }
        out
    }

    let mut out = [0; N];
    let mut at = 0;
    let mut i = 0;
    while i < parts.len() {
        match parts[i] {
            Part::Html(html) => {
                out = copy(out, at, html.as_bytes());
                at += html.len();
            }
            Part::Text(text) => {
                let text = text.as_bytes();
                let mut j = 0;
                while j < text.len() {
                    match entity(text[j]) {
                        Some(entity) => {
                            out = copy(out, at, entity);
                            at += entity.len();
                        }
                        None => {
                            out[at] = text[j];
                            at += 1;
                        }
                    }
                    j += 1;
                }
            }
        }
        i += 1;
    }
    assert!(at == N);
    out
}

/// Returns what [`join`] made as a string.
pub const fn joined_str(joined: &[u8]) -> &str {
    match str::from_utf8(joined) {
        Ok(html) => html,
        // The parts were strings, and they're only cut next to ASCII.
        Err(_) => unreachable!(),
    }
}

use crate::{Error, Result};
use proc_macro::Literal;

/// Returns the value of a string literal.
pub fn string(literal: &Literal) -> Result<String> {
    let source = literal.to_string();
    let invalid = || Error::new(literal.span(), "expected a string literal");

    if let Some(raw) = source.strip_prefix('r') {
        let hashes = raw.len() - raw.trim_start_matches('#').len();
        let body = raw.get(hashes + 1..raw.len().wrapping_sub(hashes + 1));
        return body.map(str::to_owned).ok_or_else(invalid);
    }

    let body = source
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .ok_or_else(invalid)?;
    unescape(body).ok_or_else(invalid)
}

/// Returns the text of a string or number literal, for attribute values.
pub fn text(literal: &Literal) -> Result<String> {
    let source = literal.to_string();
    if source.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return Ok(source);
    }
    string(literal)
}

fn unescape(body: &str) -> Option<String> {
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars();

    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next()? {
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            '0' => out.push('\0'),
            c @ ('\\' | '\'' | '"') => out.push(c),
            'x' => {
                let hex = chars.as_str().get(..2)?;
                out.push(u8::from_str_radix(hex, 16).ok()? as char);
                chars = chars.as_str()[2..].chars();
            }
            'u' => {
                let rest = chars.as_str().strip_prefix('{')?;
                let (hex, rest) = rest.split_once('}')?;
                let code = u32::from_str_radix(&hex.replace('_', ""), 16).ok()?;
                out.push(char::from_u32(code)?);
                chars = rest.chars();
            }
            // A backslash at the end of a line skips the whitespace after it.
            '\n' | '\r' => chars = chars.as_str().trim_start().chars(),
            _ => return None,
        }
    }

    Some(out)
}

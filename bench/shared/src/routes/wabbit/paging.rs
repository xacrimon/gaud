/// The period to limit a list to, in EVE time. Both are values of a `datetime-local` input,
/// which may be empty.
#[derive(Clone, Default, Debug)]
pub struct Period {
    pub since: String,
    pub until: String,
}

/// A page of a long list, which starts after the last entry of the previous page.
#[derive(Clone, Default, Debug)]
pub struct Scrolled {
    pub period: Period,
    /// The key of that entry. Empty for the first page.
    pub before: String,
}

pub fn quoted(value: &str, out: &mut String) {
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
}

/// Returns `path` with the fields as its query string. Empty fields are left out.
pub fn link(path: &str, fields: &[(&str, &str)]) -> String {
    let mut out = path.to_owned();
    let mut between = '?';
    for (name, value) in fields {
        if value.is_empty() {
            continue;
        }
        out.push(between);
        out.push_str(name);
        out.push('=');
        quoted(value, &mut out);
        between = '&';
    }
    out
}

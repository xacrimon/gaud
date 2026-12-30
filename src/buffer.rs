use alloc::string::String;
use core::fmt;
use core::slice;

/// The output that templates render into.
///
/// Text pushed into it is escaped, unless it goes through
/// [`push_unescaped`](Buffer::push_unescaped).
#[derive(Default)]
pub struct Buffer {
    out: String,
}

impl Buffer {
    /// Creates an empty buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an empty buffer with room for `capacity` bytes.
    pub fn with_capacity(capacity: usize) -> Self {
        Self::from_string(String::with_capacity(capacity))
    }

    /// Creates a buffer that appends to `out`, which is kept as is.
    pub fn from_string(out: String) -> Self {
        Self { out }
    }

    /// Returns the rendered HTML.
    pub fn into_string(self) -> String {
        self.out
    }

    /// Returns the HTML rendered so far.
    pub fn as_str(&self) -> &str {
        &self.out
    }

    /// Appends `html` without escaping it.
    ///
    /// This is an XSS hole if `html` contains anything user controlled that
    /// wasn't escaped or sanitized.
    #[inline]
    pub fn push_unescaped(&mut self, html: &str) {
        // SAFETY: The pointer and length are those of a `str`.
        unsafe { self.push_unescaped_raw(html.as_ptr(), html.len()) }
    }

    /// Appends `text`, escaping `&`, `<`, `>` and `"`.
    #[inline]
    pub fn push_text(&mut self, text: &str) {
        // SAFETY: The pointer and length are those of a `str`.
        unsafe { self.push_text_raw(text.as_ptr(), text.len()) }
    }

    /// Appends `text` escaped and drops it.
    ///
    /// A template calls this for a `String` that a call gave it, which
    /// saves it the code to free the string.
    #[doc(hidden)]
    #[inline(never)]
    pub fn push_owned(&mut self, text: String) {
        self.escape(&text);
    }

    // The functions below are `extern "C"` because that keeps them from
    // unwinding, so a template that holds on to something while it calls them
    // doesn't need cleanup code for it. The strings are passed as a pointer
    // and a length since a `&str` gets copied around at every call in an
    // unoptimized build.

    /// # Safety
    ///
    /// `html` and `len` have to be the parts of a `str`.
    unsafe extern "C" fn push_unescaped_raw(&mut self, html: *const u8, len: usize) {
        // SAFETY: The caller gave us the parts of a `str`.
        let html = unsafe { str::from_utf8_unchecked(slice::from_raw_parts(html, len)) };
        self.out.push_str(html);
    }

    /// # Safety
    ///
    /// `text` and `len` have to be the parts of a `str`.
    unsafe extern "C" fn push_text_raw(&mut self, text: *const u8, len: usize) {
        // SAFETY: The caller gave us the parts of a `str`.
        self.escape(unsafe { str::from_utf8_unchecked(slice::from_raw_parts(text, len)) });
    }

    /// Does what [`push_text`](Buffer::push_text) does. Taking the `String`
    /// keeps a template from having to load what it points to.
    #[allow(improper_ctypes_definitions)]
    pub(crate) extern "C" fn push_string(&mut self, text: &String) {
        self.escape(text);
    }

    #[inline]
    fn escape(&mut self, text: &str) {
        // All four are below 64, so one shift tests for them.
        const SPECIAL: u64 = 1 << b'&' | 1 << b'<' | 1 << b'>' | 1 << b'"';

        let bytes = text.as_bytes();
        // SAFETY: We only cut `text` next to ASCII bytes and put ASCII in
        // between the pieces, so `out` stays valid UTF-8.
        let out = unsafe { self.out.as_mut_vec() };
        out.reserve(bytes.len());

        let mut start = 0;
        for (i, &b) in bytes.iter().enumerate() {
            if b >= 64 || SPECIAL >> b & 1 == 0 {
                continue;
            }
            out.extend_from_slice(&bytes[start..i]);
            // Each arm copies a constant length, which is a lot cheaper than
            // one copy of a length that's picked at runtime.
            match b {
                b'&' => out.extend_from_slice(b"&amp;"),
                b'<' => out.extend_from_slice(b"&lt;"),
                b'>' => out.extend_from_slice(b"&gt;"),
                _ => out.extend_from_slice(b"&quot;"),
            }
            start = i + 1;
        }
        out.extend_from_slice(&bytes[start..]);
    }

    /// Appends `value` through its `Display` impl, escaping the output.
    pub fn push_display(&mut self, value: &dyn fmt::Display) {
        let _ = fmt::Write::write_fmt(self, format_args!("{value}"));
    }

    pub(crate) extern "C" fn push_u64(&mut self, mut n: u64) {
        let mut digits = [0u8; 20];
        let mut i = digits.len();
        loop {
            i -= 1;
            digits[i] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        // SAFETY: We only wrote ASCII digits.
        self.out
            .push_str(unsafe { str::from_utf8_unchecked(&digits[i..]) });
    }

    pub(crate) extern "C" fn push_i64(&mut self, n: i64) {
        if n < 0 {
            self.out.push('-');
        }
        self.push_u64(n.unsigned_abs());
    }
}

impl fmt::Write for Buffer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.escape(s);
        Ok(())
    }
}

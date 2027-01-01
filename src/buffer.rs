use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::ptr;
use core::slice;

/// The output that templates render into.
///
/// Text pushed into it is escaped, unless it goes through
/// [`push_unescaped`](Buffer::push_unescaped).
#[derive(Debug, Default)]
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
        // SAFETY: The caller gave us the parts of a `str`, so it's valid
        // UTF-8 that we append.
        unsafe { append(self.out.as_mut_vec(), html, len) };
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

    // The functions below push a piece of HTML and then a value, which is
    // what a template does for a splice that has markup in front of it. One
    // call for both is less code in the template than two. They each have
    // their own copy of `append` for the HTML, as calling one costs about as
    // much as the copy does.

    #[inline]
    pub(crate) fn push_text_after(&mut self, html: &str, text: &str) {
        // SAFETY: The pointers and lengths are those of two `str`s.
        unsafe { self.push_text_after_raw(html.as_ptr(), html.len(), text.as_ptr(), text.len()) }
    }

    #[inline]
    pub(crate) fn push_string_after(&mut self, html: &str, text: &String) {
        // SAFETY: The pointer and length are those of a `str`.
        unsafe { self.push_string_after_raw(html.as_ptr(), html.len(), text) }
    }

    #[inline]
    pub(crate) fn push_u64_after(&mut self, html: &str, n: u64) {
        // SAFETY: The pointer and length are those of a `str`.
        unsafe { self.push_u64_after_raw(html.as_ptr(), html.len(), n) }
    }

    #[inline]
    pub(crate) fn push_i64_after(&mut self, html: &str, n: i64) {
        // SAFETY: The pointer and length are those of a `str`.
        unsafe { self.push_i64_after_raw(html.as_ptr(), html.len(), n) }
    }

    #[inline(never)]
    pub(crate) fn push_owned_after(&mut self, html: &str, text: String) {
        self.out.push_str(html);
        self.escape(&text);
    }

    pub(crate) fn push_display_after(&mut self, html: &str, value: &dyn fmt::Display) {
        self.out.push_str(html);
        self.push_display(value);
    }

    /// # Safety
    ///
    /// `html` and `html_len` have to be the parts of a `str`, and so do
    /// `text` and `len`.
    unsafe extern "C" fn push_text_after_raw(
        &mut self,
        html: *const u8,
        html_len: usize,
        text: *const u8,
        len: usize,
    ) {
        // SAFETY: The caller gave us the parts of two `str`s.
        unsafe {
            append(self.out.as_mut_vec(), html, html_len);
            self.push_text_raw(text, len);
        }
    }

    /// # Safety
    ///
    /// `html` and `len` have to be the parts of a `str`.
    #[allow(improper_ctypes_definitions)]
    unsafe extern "C" fn push_string_after_raw(
        &mut self,
        html: *const u8,
        len: usize,
        text: &String,
    ) {
        // SAFETY: The caller gave us the parts of a `str`.
        unsafe { append(self.out.as_mut_vec(), html, len) };
        self.escape(text);
    }

    /// # Safety
    ///
    /// `html` and `len` have to be the parts of a `str`.
    unsafe extern "C" fn push_u64_after_raw(&mut self, html: *const u8, len: usize, n: u64) {
        // SAFETY: The caller gave us the parts of a `str`.
        unsafe { append(self.out.as_mut_vec(), html, len) };
        self.push_u64(n);
    }

    /// # Safety
    ///
    /// `html` and `len` have to be the parts of a `str`.
    unsafe extern "C" fn push_i64_after_raw(&mut self, html: *const u8, len: usize, n: i64) {
        // SAFETY: The caller gave us the parts of a `str`.
        unsafe { append(self.out.as_mut_vec(), html, len) };
        self.push_i64(n);
    }

    // This is one function that isn't inlined, as it's too much code to have
    // a copy of in everything that pushes text.
    #[inline(never)]
    fn escape(&mut self, text: &str) {
        let bytes = text.as_bytes();
        // SAFETY: We only cut `text` next to ASCII bytes and put ASCII in
        // between the pieces, so `out` stays valid UTF-8.
        let out = unsafe { self.out.as_mut_vec() };
        out.reserve(bytes.len());

        let mut start = 0;
        // Each arm copies a constant length, which is a lot cheaper than one
        // copy of a length that's picked at runtime.
        macro_rules! escape_at {
            ($at:expr) => {{
                let at = $at;
                // SAFETY: `start..at` is inside `bytes`.
                unsafe { append(out, bytes.as_ptr().add(start), at - start) };
                match bytes[at] {
                    b'&' => out.extend_from_slice(b"&amp;"),
                    b'<' => out.extend_from_slice(b"&lt;"),
                    b'>' => out.extend_from_slice(b"&gt;"),
                    _ => out.extend_from_slice(b"&quot;"),
                }
                start = at + 1;
            }};
        }
        // Escapes the bytes that `$found` has a bit for, where the bit of
        // the byte at `$base + n` is in the `n`th group of `1 << $shift`.
        macro_rules! escape_found {
            ($base:expr, $found:expr, $shift:expr) => {{
                let mut found: u64 = $found;
                while found != 0 {
                    escape_at!($base + (found.trailing_zeros() >> $shift) as usize);
                    found &= found - 1;
                }
            }};
        }

        let mut i = 0;
        #[cfg(any(
            all(
                target_arch = "aarch64",
                target_endian = "little",
                target_feature = "neon"
            ),
            all(target_arch = "x86_64", target_feature = "sse2"),
        ))]
        while i + 16 <= bytes.len() {
            // SAFETY: There are 16 bytes left at `i`.
            let found = unsafe { scan::specials_16(bytes.as_ptr().add(i)) };
            escape_found!(i, found, scan::SHIFT_16);
            i += 16;
        }
        while i + 8 <= bytes.len() {
            let word = u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap());
            escape_found!(i, scan::specials_8(word), 3);
            i += 8;
        }
        while i < bytes.len() {
            if scan::special(bytes[i]) {
                escape_at!(i);
            }
            i += 1;
        }
        // SAFETY: `start` is at most the length of `bytes`.
        unsafe { append(out, bytes.as_ptr().add(start), bytes.len() - start) };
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
        // SAFETY: `i..` is inside `digits`, which are all ASCII.
        unsafe {
            append(
                self.out.as_mut_vec(),
                digits.as_ptr().add(i),
                digits.len() - i,
            )
        };
    }

    /// Appends `n` with zeros in front of it until it's `width` long. If
    /// it's `negative`, a `-` comes first and counts towards the width.
    pub(crate) fn push_padded(&mut self, mut negative: bool, mut n: u64, width: usize) {
        // The 20 digits a `u64` can have, with room in front of them for as
        // many zeros and the sign.
        let mut out = [b'0'; 41];
        let mut i = out.len();
        loop {
            i -= 1;
            out[i] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        let mut zeros = width.saturating_sub(out.len() - i + negative as usize);
        if zeros > 20 {
            if negative {
                self.out.push('-');
                negative = false;
            }
            while zeros > 20 {
                self.out.push('0');
                zeros -= 1;
            }
        }
        i -= zeros;
        if negative {
            i -= 1;
            out[i] = b'-';
        }
        // SAFETY: `i..` is inside `out`, which is all ASCII.
        unsafe { append(self.out.as_mut_vec(), out.as_ptr().add(i), out.len() - i) };
    }

    /// Appends `value` with `decimals` digits after the point, which is
    /// what `{:.2}` gives for two.
    pub(crate) fn push_fixed(&mut self, value: f64, decimals: usize) {
        const POWERS: [u64; 16] = {
            let mut powers = [1; 16];
            let mut i = 1;
            while i < powers.len() {
                powers[i] = powers[i - 1] * 10;
                i += 1;
            }
            powers
        };
        // Below this, a product still has bits for what's after the point.
        const LIMIT: f64 = (1u64 << 50) as f64;

        if let Some(&scale) = POWERS.get(decimals) {
            let scaled = value.abs() * scale as f64;
            // This is false for a NaN.
            if scaled < LIMIT {
                let whole = scaled as u64;
                let rest = scaled - whole as f64;
                // The product can be off by this much, so anything closer to
                // a half than that could round either way and is left to
                // `core::fmt`, which gets it right.
                if (rest - 0.5).abs() > scaled * f64::EPSILON {
                    let rounded = whole + (rest > 0.5) as u64;
                    if value.is_sign_negative() {
                        self.out.push('-');
                    }
                    self.push_u64(rounded / scale);
                    if decimals > 0 {
                        self.out.push('.');
                        self.push_padded(false, rounded % scale, decimals);
                    }
                    return;
                }
            }
        }
        let _ = fmt::Write::write_fmt(self, format_args!("{value:.decimals$}"));
    }

    pub(crate) extern "C" fn push_i64(&mut self, n: i64) {
        if n < 0 {
            self.out.push('-');
        }
        self.push_u64(n.unsigned_abs());
    }
}

/// Appends the `len` bytes at `src` to `out`.
///
/// Most of what a template pushes is short, and calling `memcpy` for that
/// costs more than the copy. Up to 32 bytes are copied here as two loads and
/// two stores that overlap when `len` isn't a power of two.
///
/// # Safety
///
/// `src` has to be valid for reading `len` bytes.
#[inline(always)]
unsafe fn append(out: &mut Vec<u8>, src: *const u8, len: usize) {
    /// Copies the first and the last `size_of::<T>()` of `len` bytes.
    #[inline(always)]
    unsafe fn copy_ends<T>(src: *const u8, dst: *mut u8, len: usize) {
        let last = len - size_of::<T>();
        // SAFETY: The caller says that both ends are inside `len` bytes
        // which can be read from `src` and written to `dst`.
        unsafe {
            let (start, end) = (
                src.cast::<T>().read_unaligned(),
                src.add(last).cast::<T>().read_unaligned(),
            );
            dst.cast::<T>().write_unaligned(start);
            dst.add(last).cast::<T>().write_unaligned(end);
        }
    }

    out.reserve(len);
    // SAFETY: We reserved room for `len` bytes after the ones in `out`, and
    // each branch copies a `T` that's no larger than `len`.
    unsafe {
        let dst = out.as_mut_ptr().add(out.len());
        match len {
            0 => {}
            1 => *dst = *src,
            2..4 => copy_ends::<u16>(src, dst, len),
            4..8 => copy_ends::<u32>(src, dst, len),
            8..16 => copy_ends::<u64>(src, dst, len),
            16..=32 => copy_ends::<u128>(src, dst, len),
            _ => ptr::copy_nonoverlapping(src, dst, len),
        }
        out.set_len(out.len() + len);
    }
}

impl From<String> for Buffer {
    fn from(out: String) -> Self {
        Buffer::from_string(out)
    }
}

impl From<Buffer> for String {
    fn from(buf: Buffer) -> Self {
        buf.into_string()
    }
}

/// Writes text that's escaped like everything else, so a `write!` can't be
/// used to put markup in.
impl fmt::Write for Buffer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.escape(s);
        Ok(())
    }
}

/// Finds the bytes that [`Buffer::escape`] has to replace, several at a time.
///
/// `"` and `&` only differ in one bit, and so do `<` and `>`. Each pair is
/// one comparison once that bit is masked off.
mod scan {
    const QUOTE_AMP: (u8, u8) = (!(b'"' ^ b'&'), b'"');
    const LT_GT: (u8, u8) = (!(b'<' ^ b'>'), b'<');

    const fn repeat(byte: u8) -> u64 {
        u64::from_ne_bytes([byte; 8])
    }

    #[inline]
    pub(super) fn special(byte: u8) -> bool {
        // All four are below 64, so one shift tests for them.
        const SPECIAL: u64 = 1 << b'&' | 1 << b'<' | 1 << b'>' | 1 << b'"';
        byte < 64 && SPECIAL >> byte & 1 != 0
    }

    /// Returns a word with the top bit of every byte set that's one of the
    /// four in `word`.
    #[inline]
    pub(super) fn specials_8(word: u64) -> u64 {
        const LOW: u64 = repeat(0x7f);
        // The top bit of a byte ends up set if any bit of it was. Adding to
        // the low seven bits can't carry into the next byte, so a match
        // doesn't make the bytes after it look like one.
        const fn nonzero(word: u64) -> u64 {
            ((word & LOW) + LOW) | word
        }
        let quote_amp = (word & repeat(QUOTE_AMP.0)) ^ repeat(QUOTE_AMP.1);
        let lt_gt = (word & repeat(LT_GT.0)) ^ repeat(LT_GT.1);
        !(nonzero(quote_amp) & nonzero(lt_gt)) & !LOW
    }

    #[cfg(all(
        target_arch = "aarch64",
        target_endian = "little",
        target_feature = "neon"
    ))]
    pub(super) const SHIFT_16: u32 = 2;

    /// Returns four bits for each of the 16 bytes at `bytes`, with one of
    /// them set if the byte is one of the four.
    ///
    /// # Safety
    ///
    /// `bytes` has to be valid for reading 16 bytes.
    #[cfg(all(
        target_arch = "aarch64",
        target_endian = "little",
        target_feature = "neon"
    ))]
    #[inline]
    pub(super) unsafe fn specials_16(bytes: *const u8) -> u64 {
        use core::arch::aarch64::*;
        // SAFETY: The caller says that there are 16 bytes to load, and the
        // rest only needs NEON.
        unsafe {
            let bytes = vld1q_u8(bytes);
            let quote_amp = vceqq_u8(
                vandq_u8(bytes, vdupq_n_u8(QUOTE_AMP.0)),
                vdupq_n_u8(QUOTE_AMP.1),
            );
            let lt_gt = vceqq_u8(vandq_u8(bytes, vdupq_n_u8(LT_GT.0)), vdupq_n_u8(LT_GT.1));
            let found = vreinterpretq_u16_u8(vorrq_u8(quote_amp, lt_gt));
            // NEON has no way to get a bit per byte, so we narrow the 16
            // bytes of ones or zeros down to a nibble each.
            let nibbles = vget_lane_u64(vreinterpret_u64_u8(vshrn_n_u16(found, 4)), 0);
            nibbles & 0x8888_8888_8888_8888
        }
    }

    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    pub(super) const SHIFT_16: u32 = 0;

    /// Returns a bit for each of the 16 bytes at `bytes`, which is set if
    /// the byte is one of the four.
    ///
    /// # Safety
    ///
    /// `bytes` has to be valid for reading 16 bytes.
    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    #[inline]
    pub(super) unsafe fn specials_16(bytes: *const u8) -> u64 {
        use core::arch::x86_64::*;
        // SAFETY: The caller says that there are 16 bytes to load, and the
        // rest only needs SSE2.
        unsafe {
            let bytes = _mm_loadu_si128(bytes.cast());
            let quote_amp = _mm_cmpeq_epi8(
                _mm_and_si128(bytes, _mm_set1_epi8(QUOTE_AMP.0 as i8)),
                _mm_set1_epi8(QUOTE_AMP.1 as i8),
            );
            let lt_gt = _mm_cmpeq_epi8(
                _mm_and_si128(bytes, _mm_set1_epi8(LT_GT.0 as i8)),
                _mm_set1_epi8(LT_GT.1 as i8),
            );
            _mm_movemask_epi8(_mm_or_si128(quote_amp, lt_gt)) as u32 as u64
        }
    }
}

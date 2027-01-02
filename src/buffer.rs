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

// A template knows how long each piece of its markup is, and calls the
// function for that length. `append` has to branch on the length, and the
// pieces differ too much in it for those branches to be predicted.

/// Defines the functions that append markup of up to four bytes, which they
/// take as a little endian word. That's less code for a template than
/// pointing to a string, and the length doesn't have to be passed either.
macro_rules! sized_pushes {
    ($($name:ident $grow:ident $len:literal)*) => {$(
        #[doc(hidden)]
        pub extern "C" fn $name(&mut self, word: u32) {
            if self.room() < 4 {
                return self.$grow(word);
            }
            // SAFETY: The macros only pass whole strings here, and there's
            // room for the word, which is at least as long as what's kept
            // of it.
            unsafe {
                let out = self.out.as_mut_vec();
                let dst = out.as_mut_ptr().add(out.len());
                dst.cast::<u32>().write_unaligned(word.to_le());
                out.set_len(out.len() + $len);
            }
        }

        #[cold]
        #[inline(never)]
        extern "C" fn $grow(&mut self, word: u32) {
            self.grow(4);
            self.$name(word)
        }
    )*};
}

/// Defines the functions that append markup with a length in `$range`, which
/// is copied as two `$block`s that overlap.
macro_rules! ranged_pushes {
    ($($name:ident $raw:ident $grow:ident $range:pat, $block:ty)*) => {$(
        #[doc(hidden)]
        #[inline]
        pub fn $name(&mut self, html: &str) {
            match html.len() {
                // SAFETY: The pointer and length are those of a `str`, and
                // the length is in the range.
                $range => unsafe { self.$raw(html.as_ptr(), html.len()) },
                _ => self.push_unescaped(html),
            }
        }

        /// # Safety
        ///
        /// `html` and `len` have to be the parts of a `str`, and `len` has
        /// to be in the range that this is for.
        unsafe extern "C" fn $raw(&mut self, html: *const u8, len: usize) {
            if self.room() < len {
                // SAFETY: These are what we were given.
                return unsafe { self.$grow(html, len) };
            }
            // SAFETY: The caller gave us the parts of a `str`. There's room
            // for `len` bytes, which is at least one block and at most two.
            unsafe {
                let out = self.out.as_mut_vec();
                copy_ends::<$block>(html, out.as_mut_ptr().add(out.len()), len);
                out.set_len(out.len() + len);
            }
        }

        /// # Safety
        ///
        /// The same as for the function that this makes room for.
        #[cold]
        #[inline(never)]
        unsafe extern "C" fn $grow(&mut self, html: *const u8, len: usize) {
            self.grow(len);
            // SAFETY: The caller says so.
            unsafe { self.$raw(html, len) }
        }
    )*};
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

    /// Starts a `class` attribute whose classes each come with a space in
    /// front, and returns where they start.
    pub(crate) fn open_class(&mut self) -> usize {
        self.out.push_str(" class=");
        self.out.len()
    }

    /// Ends the attribute that [`open_class`](Buffer::open_class) started at
    /// `start`, or takes it back if no class was written.
    pub(crate) fn close_class(&mut self, start: usize) {
        if self.out.len() == start {
            return self.out.truncate(start - " class=".len());
        }
        // The space of the first class is where the quote goes.
        debug_assert_eq!(self.out.as_bytes()[start], b' ');
        self.out.replace_range(start..=start, "\"");
        self.out.push('"');
    }

    /// Returns how many bytes can be appended before `out` has to grow.
    #[inline(always)]
    fn room(&self) -> usize {
        self.out.capacity() - self.out.len()
    }

    // The functions that templates call check for room themselves and leave
    // growing to a function of their own, which then calls them again. That
    // keeps them from needing a stack frame, which costs about as much as
    // the short copies they make.
    #[cold]
    #[inline(never)]
    fn grow(&mut self, additional: usize) {
        self.out.reserve(additional);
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
        if len > SHORT || self.room() < len {
            // SAFETY: These are what we were given.
            return unsafe { self.push_unescaped_slow(html, len) };
        }
        // SAFETY: The caller gave us the parts of a `str`, so it's valid
        // UTF-8 that we append, and there's room for it.
        unsafe { append_short(self.out.as_mut_vec(), html, len) };
    }

    /// Does what [`push_unescaped_raw`](Buffer::push_unescaped_raw) does
    /// for markup that's long or that there's no room for.
    ///
    /// # Safety
    ///
    /// `html` and `len` have to be the parts of a `str`.
    #[cold]
    #[inline(never)]
    unsafe extern "C" fn push_unescaped_slow(&mut self, html: *const u8, len: usize) {
        // SAFETY: The caller gave us the parts of a `str`.
        unsafe { append(self.out.as_mut_vec(), html, len) };
    }

    sized_pushes! {
        __gaud_push_1 grow_push_1 1
        __gaud_push_2 grow_push_2 2
        __gaud_push_3 grow_push_3 3
        __gaud_push_4 grow_push_4 4
    }

    ranged_pushes! {
        __gaud_push_8 push_8_raw grow_push_8 5..=8, [u8; 4]
        __gaud_push_16 push_16_raw grow_push_16 9..=16, [u8; 8]
        __gaud_push_32 push_32_raw grow_push_32 17..=32, [u8; 16]
        __gaud_push_64 push_64_raw grow_push_64 33..=64, [u8; 32]
        __gaud_push_128 push_128_raw grow_push_128 65..=128, [u8; 64]
    }

    /// # Safety
    ///
    /// `text` and `len` have to be the parts of a `str`.
    // This is one function that isn't inlined, as it's too much code to have
    // a copy of in everything that pushes text.
    #[inline(never)]
    unsafe extern "C" fn push_text_raw(&mut self, text: *const u8, len: usize) {
        // SAFETY: The caller gave us the parts of a `str`, which is valid
        // UTF-8 that can be read for `len` bytes. All of it is appended here,
        // and only if there's room for as many after the ones in `out`.
        unsafe {
            if self.room() < len {
                return self.grow_push_text(text, len);
            }
            let out = self.out.as_mut_vec();
            if copy_clean(text, out.as_mut_ptr().add(out.len()), len) {
                out.set_len(out.len() + len);
                return;
            }
            self.escape_specials(text, len);
        }
    }

    /// # Safety
    ///
    /// `text` and `len` have to be the parts of a `str`.
    #[cold]
    #[inline(never)]
    unsafe extern "C" fn grow_push_text(&mut self, text: *const u8, len: usize) {
        self.grow(len);
        // SAFETY: The caller says so.
        unsafe { self.push_text_raw(text, len) }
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
        // SAFETY: The caller gave us the parts of two `str`s, and the first
        // is only appended here if it's short and there's room for it.
        unsafe {
            if html_len > SHORT || self.room() < html_len {
                return self.push_text_after_slow(html, html_len, text, len);
            }
            append_short(self.out.as_mut_vec(), html, html_len);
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
        // SAFETY: The caller gave us the parts of a `str`, which is only
        // appended here if it's short and there's room for it.
        unsafe {
            if len > SHORT || self.room() < len {
                return self.push_text_after_slow(html, len, text.as_ptr(), text.len());
            }
            append_short(self.out.as_mut_vec(), html, len);
        }
        self.escape(text);
    }

    /// # Safety
    ///
    /// `html` and `len` have to be the parts of a `str`.
    unsafe extern "C" fn push_u64_after_raw(&mut self, html: *const u8, len: usize, n: u64) {
        // SAFETY: The caller gave us the parts of a `str`, which is only
        // appended here if it's short and there's room for it.
        unsafe {
            if len > SHORT || self.room() < len {
                return self.push_u64_after_slow(html, len, n);
            }
            append_short(self.out.as_mut_vec(), html, len);
        }
        self.push_u64(n);
    }

    /// # Safety
    ///
    /// `html` and `len` have to be the parts of a `str`.
    unsafe extern "C" fn push_i64_after_raw(&mut self, html: *const u8, len: usize, n: i64) {
        // SAFETY: The caller gave us the parts of a `str`.
        unsafe { self.push_unescaped_raw(html, len) };
        self.push_i64(n);
    }

    // These two do what the functions above do for markup that's long or
    // that there's no room for.

    /// # Safety
    ///
    /// `html` and `html_len` have to be the parts of a `str`, and so do
    /// `text` and `len`.
    #[cold]
    #[inline(never)]
    unsafe extern "C" fn push_text_after_slow(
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
    #[cold]
    #[inline(never)]
    unsafe extern "C" fn push_u64_after_slow(&mut self, html: *const u8, len: usize, n: u64) {
        // SAFETY: The caller gave us the parts of a `str`.
        unsafe { append(self.out.as_mut_vec(), html, len) };
        self.push_u64(n);
    }

    #[inline(always)]
    fn escape(&mut self, text: &str) {
        // SAFETY: The pointer and length are those of a `str`.
        unsafe { self.push_text_raw(text.as_ptr(), text.len()) }
    }

    /// Appends `text` escaped, for text that has something to escape in it.
    ///
    /// # Safety
    ///
    /// `text` and `len` have to be the parts of a `str`.
    #[cold]
    #[inline(never)]
    unsafe extern "C" fn escape_specials(&mut self, text: *const u8, len: usize) {
        // SAFETY: The caller gave us the parts of a `str`.
        let bytes = unsafe { slice::from_raw_parts(text, len) };
        // SAFETY: We only cut `text` next to ASCII bytes and put ASCII in
        // between the pieces, so `out` stays valid UTF-8.
        let out = unsafe { self.out.as_mut_vec() };

        let (mut start, mut i) = (0, 0);
        while i < bytes.len() {
            let left = bytes.len() - i;
            // What's found has the bit of the byte at `i + n` in its `n`th
            // group of `1 << shift`.
            let (mut found, shift, step);
            #[cfg(any(
                all(
                    target_arch = "aarch64",
                    target_endian = "little",
                    target_feature = "neon"
                ),
                all(target_arch = "x86_64", target_feature = "sse2"),
            ))]
            if left >= 16 {
                // SAFETY: There are 16 bytes left at `i`.
                found = unsafe { scan::specials_16(bytes.as_ptr().add(i)) };
                (shift, step) = (scan::SHIFT_16, 16);
            } else {
                (found, step) = scan::specials_up_to_8(&bytes[i..]);
                shift = 3;
            }
            #[cfg(not(any(
                all(
                    target_arch = "aarch64",
                    target_endian = "little",
                    target_feature = "neon"
                ),
                all(target_arch = "x86_64", target_feature = "sse2"),
            )))]
            {
                let _ = left;
                (found, step) = scan::specials_up_to_8(&bytes[i..]);
                shift = 3;
            }
            while found != 0 {
                let at = i + (found.trailing_zeros() >> shift) as usize;
                // SAFETY: `start..at` is inside `bytes`.
                unsafe { append(out, bytes.as_ptr().add(start), at - start) };
                out.extend_from_slice(match bytes[at] {
                    b'&' => b"&amp;",
                    b'<' => b"&lt;",
                    b'>' => b"&gt;",
                    _ => b"&quot;",
                });
                start = at + 1;
                found &= found - 1;
            }
            i += step;
        }
        // SAFETY: `start` is at most the length of `bytes`.
        unsafe { append(out, bytes.as_ptr().add(start), bytes.len() - start) };
    }

    /// Appends `value` through its `Display` impl, escaping the output.
    pub fn push_display(&mut self, value: &dyn fmt::Display) {
        let _ = fmt::Write::write_fmt(self, format_args!("{value}"));
    }

    pub(crate) extern "C" fn push_u64(&mut self, n: u64) {
        if self.room() < 20 {
            return self.grow_push_u64(n);
        }
        // SAFETY: We only append ASCII digits. A `u64` has at most 20 of
        // them, which there's room for.
        unsafe {
            let out = self.out.as_mut_vec();
            let start = out.as_mut_ptr().add(out.len());
            let len = if n < 100 {
                // Both digits are written, and the second one is left out of
                // the length if there's only one.
                let pair = PAIRS.as_ptr().add(n as usize * 2).cast::<u16>();
                let pair = u16::from_le(pair.read_unaligned());
                let one = n < 10;
                let digits = if one { pair >> 8 } else { pair };
                start.cast::<u16>().write_unaligned(digits.to_le());
                2 - one as usize
            } else {
                let len = digits(n);
                write_digits(start.add(len), n);
                len
            };
            out.set_len(out.len() + len);
        }
    }

    #[cold]
    #[inline(never)]
    extern "C" fn grow_push_u64(&mut self, n: u64) {
        self.grow(20);
        self.push_u64(n)
    }

    /// Appends `n` with zeros in front of it until it's `width` long. If
    /// it's `negative`, a `-` comes first and counts towards the width.
    pub(crate) fn push_padded(&mut self, negative: bool, n: u64, width: usize) {
        let digits = digits(n);
        let sign = negative as usize;
        let len = width.max(digits + sign);
        // SAFETY: We only append ASCII.
        let out = unsafe { self.out.as_mut_vec() };
        let zeros = len - sign - digits;
        // The 8 are for the word of zeros, which is written whole.
        out.reserve(len + 8);
        // SAFETY: We reserved room for `len` bytes, which is the sign, the
        // zeros and then the digits, and for the word on top of that.
        unsafe {
            let start = out.as_mut_ptr().add(out.len());
            *start = b'-';
            if zeros <= 8 {
                // There are rarely more, and `write_bytes` is a call.
                start.add(sign).cast::<[u8; 8]>().write_unaligned([b'0'; 8]);
            } else {
                start.add(sign).write_bytes(b'0', zeros);
            }
            write_digits(start.add(len), n);
            out.set_len(out.len() + len);
        }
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

/// The digits of every number below 100, which lets us write two at a time.
static PAIRS: [u8; 200] = {
    let mut pairs = [0; 200];
    let mut n = 0;
    while n < 100 {
        pairs[n * 2] = b'0' + (n / 10) as u8;
        pairs[n * 2 + 1] = b'0' + (n % 10) as u8;
        n += 1;
    }
    pairs
};

/// Returns how many digits `n` has.
#[inline]
fn digits(n: u64) -> usize {
    // Setting the lowest bit only changes a zero, which has one digit too.
    (n | 1).ilog10() as usize + 1
}

/// Writes the digits of `n` so that they end right before `end`.
///
/// # Safety
///
/// There has to be room for all of the digits before `end`.
#[inline]
unsafe fn write_digits(end: *mut u8, mut n: u64) {
    let mut at = end;
    // SAFETY: The caller says that there's room for every digit, and each
    // index into `PAIRS` is below 200.
    unsafe {
        while n >= 100 {
            at = at.sub(2);
            PAIRS
                .as_ptr()
                .add((n % 100) as usize * 2)
                .copy_to_nonoverlapping(at, 2);
            n /= 100;
        }
        if n >= 10 {
            PAIRS
                .as_ptr()
                .add(n as usize * 2)
                .copy_to_nonoverlapping(at.sub(2), 2);
        } else {
            *at.sub(1) = b'0' + n as u8;
        }
    }
}

/// Copies the `len` bytes at `src` to `dst`, and returns whether none of them
/// has to be escaped. Most text doesn't, so this is all it takes.
///
/// # Safety
///
/// `src` has to be valid for reading `len` bytes, and `dst` for writing them.
#[inline]
unsafe fn copy_clean(src: *const u8, dst: *mut u8, len: usize) -> bool {
    /// Copies the `T` at `at` and returns it as a word, where the bytes it
    /// doesn't have are zero.
    #[inline(always)]
    unsafe fn copy<T: Copy + Into<u64>>(src: *const u8, dst: *mut u8, at: usize) -> u64 {
        // SAFETY: The caller says that there's a `T` at `at` in both.
        unsafe {
            let value = src.add(at).cast::<T>().read_unaligned();
            dst.add(at).cast::<T>().write_unaligned(value);
            value.into()
        }
    }

    // SAFETY: Each branch only copies what's inside of `len` bytes. The last
    // copy of each ends at `len` and overlaps the one before it.
    unsafe {
        #[cfg(any(
            all(
                target_arch = "aarch64",
                target_endian = "little",
                target_feature = "neon"
            ),
            all(target_arch = "x86_64", target_feature = "sse2"),
        ))]
        if len >= 16 {
            let mut i = 0;
            while i + 16 < len {
                if scan::copy_16(src.add(i), dst.add(i)) {
                    return false;
                }
                i += 16;
            }
            return !scan::copy_16(src.add(len - 16), dst.add(len - 16));
        }
        let found = if len >= 8 {
            let mut i = 0;
            while i + 8 < len {
                if scan::specials_8(copy::<u64>(src, dst, i)) != 0 {
                    return false;
                }
                i += 8;
            }
            scan::specials_8(copy::<u64>(src, dst, len - 8))
        } else if len >= 4 {
            scan::specials_8(copy::<u32>(src, dst, 0) | copy::<u32>(src, dst, len - 4) << 32)
        } else if len >= 2 {
            scan::specials_8(copy::<u16>(src, dst, 0) | copy::<u16>(src, dst, len - 2) << 16)
        } else if len == 1 {
            *dst = *src;
            scan::special(*src) as u64
        } else {
            0
        };
        found == 0
    }
}

/// Copies the first and the last `size_of::<T>()` of the `len` bytes at `src`
/// to `dst`, which is all of them if `len` is at most twice that.
///
/// # Safety
///
/// `len` has to be at least `size_of::<T>()`. `src` has to be valid for
/// reading `len` bytes, and `dst` for writing them.
#[inline(always)]
unsafe fn copy_ends<T>(src: *const u8, dst: *mut u8, len: usize) {
    let last = len - size_of::<T>();
    // SAFETY: The caller says that both ends are inside `len` bytes which
    // can be read from `src` and written to `dst`.
    unsafe {
        ptr::copy_nonoverlapping(src, dst, size_of::<T>());
        ptr::copy_nonoverlapping(src.add(last), dst.add(last), size_of::<T>());
    }
}

/// The longest that [`append_short`] copies.
const SHORT: usize = 128;

/// Appends the `len` bytes at `src` to `out`.
///
/// # Safety
///
/// `src` has to be valid for reading `len` bytes.
#[inline(always)]
unsafe fn append(out: &mut Vec<u8>, src: *const u8, len: usize) {
    out.reserve(len);
    // SAFETY: We reserved room for `len` bytes after the ones in `out`,
    // which the caller says can be read from `src`.
    unsafe {
        if len <= SHORT {
            append_short(out, src, len);
        } else {
            ptr::copy_nonoverlapping(src, out.as_mut_ptr().add(out.len()), len);
            out.set_len(out.len() + len);
        }
    }
}

/// Appends the `len` bytes at `src` to `out`, which has to have room for
/// them.
///
/// Most of what a template pushes is short, and calling `memcpy` for that
/// costs more than the copy. The bytes are copied here as two blocks that
/// overlap when `len` isn't a power of two.
///
/// # Safety
///
/// `len` has to be at most `SHORT`. `src` has to be valid for reading `len`
/// bytes, and `out` has to have room for as many.
#[inline(always)]
unsafe fn append_short(out: &mut Vec<u8>, src: *const u8, len: usize) {
    // SAFETY: The caller says that there's room for `len` bytes after the
    // ones in `out`, and each branch copies blocks that are no larger.
    unsafe {
        let dst = out.as_mut_ptr().add(out.len());
        if len <= 16 {
            if len >= 8 {
                copy_ends::<[u8; 8]>(src, dst, len);
            } else if len >= 4 {
                copy_ends::<[u8; 4]>(src, dst, len);
            } else if len >= 2 {
                copy_ends::<[u8; 2]>(src, dst, len);
            } else if len == 1 {
                *dst = *src;
            }
        } else if len <= 32 {
            copy_ends::<[u8; 16]>(src, dst, len);
        } else if len <= 64 {
            copy_ends::<[u8; 32]>(src, dst, len);
        } else {
            copy_ends::<[u8; 64]>(src, dst, len);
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

    /// Does what [`specials_8`] does for the first bytes of `bytes`, and
    /// returns how many of them that was, which is 8 or all of them.
    #[inline]
    pub(super) fn specials_up_to_8(bytes: &[u8]) -> (u64, usize) {
        let len = bytes.len().min(8);
        let mut word = [0; 8];
        word[..len].copy_from_slice(&bytes[..len]);
        (specials_8(u64::from_le_bytes(word)), len)
    }

    /// Copies 16 bytes from `src` to `dst`, and returns whether any of them
    /// is one of the four.
    ///
    /// # Safety
    ///
    /// `src` has to be valid for reading 16 bytes, and `dst` for writing them.
    #[cfg(any(
        all(
            target_arch = "aarch64",
            target_endian = "little",
            target_feature = "neon"
        ),
        all(target_arch = "x86_64", target_feature = "sse2"),
    ))]
    #[inline]
    pub(super) unsafe fn copy_16(src: *const u8, dst: *mut u8) -> bool {
        // SAFETY: The caller says that there are 16 bytes at both.
        unsafe {
            let found = specials_16(src) != 0;
            dst.cast::<u128>()
                .write_unaligned(src.cast::<u128>().read_unaligned());
            found
        }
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

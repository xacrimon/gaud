use gaud::Buffer;

fn escaped(text: &str) -> String {
    let mut buf = Buffer::new();
    buf.push_text(text);
    buf.into_string()
}

fn expected(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

/// Text is scanned in blocks of 16 and 8 bytes and then a byte at a time, so
/// this puts every byte at every place of strings that cover all three.
#[test]
fn every_byte_at_every_offset() {
    for len in 0..=41 {
        for at in 0..len {
            for byte in 0..=0x7f_u8 {
                let mut text = "x".repeat(len).into_bytes();
                text[at] = byte;
                let text = String::from_utf8(text).unwrap();
                assert_eq!(
                    escaped(&text),
                    expected(&text),
                    "{byte:#x} at {at} of {len}"
                );
            }
        }
    }
}

#[test]
fn neighbours_and_non_ascii() {
    let pieces = [
        "&",
        "<",
        ">",
        "\"",
        "a",
        "é",
        "日",
        "\u{1f984}",
        "'",
        "\u{a6}",
        "\u{bc}",
    ];
    // A cheap generator, so that the test needs no dependency.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..20_000 {
        let len = next() % 48;
        let text: String = (0..len)
            .map(|_| pieces[(next() % pieces.len() as u64) as usize])
            .collect();
        assert_eq!(escaped(&text), expected(&text), "{text:?}");
    }
}

#[test]
fn appends_to_what_is_there() {
    let mut buf = Buffer::from_string("<p>".to_owned());
    buf.push_text("a < b && \"c\" > d, and then enough to fill a block");
    assert_eq!(
        buf.as_str(),
        "<p>a &lt; b &amp;&amp; &quot;c&quot; &gt; d, and then enough to fill a block",
    );
}

/// Markup is copied as two blocks that overlap, with a size that depends on
/// its length, so this pushes every length around those sizes. A buffer
/// that's empty has to grow for each of them, and the other one doesn't.
#[test]
fn markup_of_every_length() {
    let html: String = ('a'..='z').chain('0'..='9').cycle().take(300).collect();
    for len in 0..=html.len() {
        for capacity in [0, 1024] {
            let mut buf = Buffer::with_capacity(capacity);
            buf.push_unescaped("<");
            buf.push_unescaped(&html[..len]);
            buf.push_unescaped(">");
            assert_eq!(buf.as_str(), format!("<{}>", &html[..len]), "{len}");
        }
    }
}

/// A template pushes its markup with the function for how long it is, and
/// markup of up to four bytes as a number.
#[test]
fn markup_in_a_template() {
    fn rendered(write: impl Fn(&mut Buffer)) -> String {
        // Nothing fits at first, so each kind of push has to grow once.
        let mut buf = Buffer::new();
        write(&mut buf);
        write(&mut buf);
        buf.into_string()
    }

    macro_rules! check {
        ($($html:literal)*) => {$(
            // The splice keeps the text on both sides of it apart.
            let twice = rendered(|buf| gaud::html_to!(buf, ($html.len()) $html (0) $html));
            let once = format!("{}{}0{}", $html.len(), $html, $html);
            assert_eq!(twice, format!("{once}{once}"));
        )*};
    }
    check! {
        "a" "ab" "abc" "abcd" "abcde" "abcdefgh" "abcdefghi" "é" "→" "é→" "ab→"
        "0123456789abcdef" "0123456789abcdefg"
        "0123456789abcdef0123456789abcdef" "0123456789abcdef0123456789abcdefg"
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdefg"
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdefg"
    }
}

/// The digits are written two at a time from the end, so this has numbers
/// with every count of them and the ones next to where that changes.
#[test]
fn integers() {
    use gaud::RenderExt;

    let mut numbers = vec![0_u64, u64::MAX];
    let mut power = 1_u64;
    for _ in 0..20 {
        numbers.extend([power - 1, power, power + 1, power / 3 * 2]);
        power = power.saturating_mul(10);
    }
    numbers.extend(0..1000);
    for n in numbers {
        assert_eq!(n.render(), n.to_string());
        let signed = n as i64;
        assert_eq!(signed.render(), signed.to_string());
        assert_eq!((n as u8).render(), (n as u8).to_string());
        assert_eq!((n as i16).render(), (n as i16).to_string());
    }
}

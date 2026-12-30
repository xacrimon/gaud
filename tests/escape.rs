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

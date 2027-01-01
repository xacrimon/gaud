use gaud::{
    DOCTYPE, Escaped, Fixed, Html, LazyText, Padded, Raw, Render, RenderExt, Scope, component,
    escaped, html, text,
};

#[test]
fn elements_and_text() {
    let cx = &Scope::new();
    let page = html!(cx,
        (DOCTYPE)
        html {
            head { meta charset="utf-8"; title { "a < b" } }
            body { p { "one" " two" } br; my-widget {} }
        }
    );
    assert_eq!(
        page.render(),
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>a &lt; b</title></head>\
         <body><p>one two</p><br><my-widget></my-widget></body></html>",
    );
}

#[test]
fn static_templates_are_const() {
    const NAV: Html<'static> = html!(nav { a href="/" { "Home" } });
    assert_eq!(NAV.render(), "<nav><a href=\"/\">Home</a></nav>");
}

#[test]
fn splices_are_escaped() {
    let cx = &Scope::new();
    let text = "say \"hi\" & <b>";
    let out = html!(cx, p title=(text) { (text) } ).render();
    assert_eq!(
        out,
        "<p title=\"say &quot;hi&quot; &amp; &lt;b&gt;\">say &quot;hi&quot; &amp; &lt;b&gt;</p>",
    );
    assert_eq!(html!(cx, (Raw("<hr>"))).render(), "<hr>");
}

#[test]
fn splice_types() {
    let cx = &Scope::new();
    let ip = std::net::Ipv4Addr::LOCALHOST;
    let out = html!(cx,
        (1u8) " " (-20i64) " " (u64::MAX) " " (1.5f64) " " (true) " " ('<') " "
        (String::from("s")) " " (ip) " " (Some(3)) (None::<u32>) " " (format_args!("{}", "<"))
    );
    assert_eq!(
        out.render(),
        "1 -20 18446744073709551615 1.5 true &lt; s 127.0.0.1 3 &lt;",
    );
}

#[test]
fn attributes() {
    let cx = &Scope::new();
    let on = true;
    let off = false;
    let title = Some("t");
    let out = html!(cx,
        input type="checkbox" checked[on] disabled[off] data-id=(7) width=100;
        a href={ "/user/" (7) "?q=" ("a&b") } title=[title] lang=[None::<&str>] "x-on:click"="go()" {}
        button hx-post="/x" aria-label="Save" {}
    );
    assert_eq!(
        out.render(),
        "<input type=\"checkbox\" checked data-id=\"7\" width=\"100\">\
         <a href=\"/user/7?q=a&amp;b\" title=\"t\" x-on:click=\"go()\"></a>\
         <button hx-post=\"/x\" aria-label=\"Save\"></button>",
    );
}

#[test]
fn class_and_id_shorthand() {
    let cx = &Scope::new();
    let active = true;
    let kind = "warn";
    let out = html!(cx,
        div.card.is-active[active].hidden[!active].(kind)."md:flex"#main-1 {}
        .w-4.-mt-2 {}
        #(kind) {}
    );
    assert_eq!(
        out.render(),
        "<div class=\"card is-active warn md:flex\" id=\"main-1\"></div>\
         <div class=\"w-4 -mt-2\"></div><div id=\"warn\"></div>",
    );
}

#[test]
fn control_flow() {
    let cx = &Scope::new();
    let items = vec![("a", 1), ("b", 2), ("c", 3)];
    let out = html!(cx,
        @for (name, n) in &items {
            @if *n == 1 { i { (name) } } @else if *n == 2 { b { (name) } } @else { (name) }
        }
        @let total: i32 = items.iter().map(|i| i.1).sum();
        @match total {
            6 => "six",
            n if n > 6 => { "more " (n) }
            _ => p { "less" }
        }
        @if let Some((name, _)) = items.first() { (name) }
        @let mut left = vec![1, 0];
        @while let Some(n) = left.pop() { (n) }
    );
    assert_eq!(out.render(), "<i>a</i><b>b</b>csixa01");
}

#[test]
#[allow(clippy::diverging_sub_expression)]
fn the_block_after_a_condition_is_the_last_one() {
    let cx = &Scope::new();
    let (n, even) = (3, false);
    let out = html!(cx,
        @if match n { 3 => !even, _ => even } { "a" }
        @if n == { 3 } { "b" }
        @if [1, 2].iter().any(|x| { *x == 1 }) { "c" }
        @for x in if even { 0..1 } else if n > 9 { 0..2 } else { 0..3 } { (x) }
        @for x in 0.. { @if x > 1 { @let _ = { break }; } (x) }
        @for x in (0..2).collect::<Vec<_>>() { (x) }
        @match if even { 1 } else { 2 } { 1 => "one", _ => "two" }
    );
    assert_eq!(out.render(), "abc0120101two");
}

#[test]
fn let_is_scoped_to_its_block() {
    let cx = &Scope::new();
    let x = 1;
    let out = html!(cx, p { @let x = 2; (x) } (x) );
    assert_eq!(out.render(), "<p>2</p>1");
}

#[test]
fn string_literal_forms() {
    let cx = &Scope::new();
    let out = html!(cx, "tab\there \u{e9} \x41" r#"raw "q""# "a\
    b" );
    assert_eq!(
        out.render(),
        "tab\there é A&quot;q&quot;ab".replace("A&quot;", "Araw &quot;")
    );
}

#[test]
fn numbers_as_attribute_values() {
    let cx = &Scope::new();
    let out = html!(cx, td a=1_000 b=-1 c=0xff d=0b101 e=007 f=1u8 .w-2.5.-mt-4 { (1) });
    assert_eq!(
        out.render(),
        "<td class=\"w-2.5 -mt-4\" a=\"1000\" b=\"-1\" c=\"255\" d=\"5\" e=\"7\" f=\"1\">1</td>",
    );
}

#[test]
fn templates_can_come_through_a_macro() {
    macro_rules! section {
        ($cx:expr, $($template:tt)*) => { html!($cx, section { $($template)* }) };
    }
    macro_rules! field {
        ($cx:expr, $name:ident, $label:literal, $value:expr, $on:expr) => {
            html!($cx, $name.$label title=$label hidden[$on && false] { $label ($value) })
        };
    }

    let cx = &Scope::new();
    let name = "Bon Bon";
    let out = section!(cx, p title=(name) class=[Some(name)] { (name) } @if name == "a" { "a" });
    assert_eq!(
        out.render(),
        "<section><p title=\"Bon Bon\" class=\"Bon Bon\">Bon Bon</p></section>",
    );
    let out = field!(cx, b, "x", 1 + 2, true || false);
    assert_eq!(out.render(), "<b class=\"x\" title=\"x\">x3</b>");
}

#[test]
fn display_fallback_prefers_render() {
    let cx = &Scope::new();
    struct Loud;
    impl std::fmt::Display for Loud {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("display")
        }
    }
    impl Render for Loud {
        fn render_to(&self, buf: &mut gaud::Buffer) {
            buf.push_unescaped("<b>render</b>");
        }
    }
    assert_eq!(html!(cx, (Loud)).render(), "<b>render</b>");
}

#[test]
fn calls_are_spliced_by_value() {
    struct Plain(u8);
    impl std::fmt::Display for Plain {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "<{}>", self.0)
        }
    }
    struct Page<'a> {
        body: Html<'a>,
    }
    impl<'a> Page<'a> {
        fn body(&self) -> &Html<'a> {
            &self.body
        }
    }
    fn owned() -> String {
        "a & b".to_owned()
    }
    fn borrowed(text: &str) -> &str {
        text
    }
    fn maybe<'a>(cx: &'a Scope, on: bool) -> Option<Html<'a>> {
        on.then(|| html!(cx, i { "on" }))
    }

    let cx = &Scope::new();
    let page = Page {
        body: html!(cx, b { (owned()) }),
    };
    let text = String::from("x<y");
    let (page, text) = (&page, &text);
    let out = html!(cx,
        (page.body()) (page.body())
        (owned()) (borrowed(text)) (text.len()) (Plain(3)) (Plain(4).to_string())
        (maybe(cx, true)) (maybe(cx, false))
        a title=(owned()) data-n=(Plain(5)) { (Raw(owned())) }
    );
    assert_eq!(
        out.render(),
        "<b>a &amp; b</b><b>a &amp; b</b>a &amp; bx&lt;y3&lt;3&gt;&lt;4&gt;<i>on</i>\
         <a title=\"a &amp; b\" data-n=\"&lt;5&gt;\">a & b</a>",
    );
    // What was only borrowed is still usable.
    assert_eq!(page.body.render(), "<b>a &amp; b</b>");
    assert_eq!(text, "x<y");
}

mod marks {
    use gaud::{Escaped, escaped};

    pub const TAG: Escaped = escaped!("rounded px-1");
}

#[test]
fn constants_are_joined_with_the_markup() {
    const CELL: Escaped = escaped!("px-3 py-2");
    const NOTE: Escaped = escaped!("a < b & \"c\"");
    const ID: Escaped = escaped!("total");

    // With nothing else in it, the template is one constant string.
    let cell = html!(td.<CELL>.text-right #<ID> title=<NOTE> { <NOTE> " é " <marks::TAG> });
    assert_eq!(
        cell.render(),
        "<td class=\"px-3 py-2 text-right\" id=\"total\" \
         title=\"a &lt; b &amp; &quot;c&quot;\">a &lt; b &amp; &quot;c&quot; é rounded px-1</td>",
    );

    let cx = &Scope::new();
    let (n, wide) = (7, true);
    let row = html!(cx,
        tr.<CELL>[wide].<marks::TAG>[!wide] {
            td class={ <CELL> " n-" (n) " " <marks::TAG> } { <NOTE> (n) <ID> }
            @if wide { <ID> }
        }
    );
    assert_eq!(
        row.render(),
        "<tr class=\"px-3 py-2\"><td class=\"px-3 py-2 n-7 rounded px-1\">\
         a &lt; b &amp; &quot;c&quot;7total</td>total</tr>",
    );
}

#[test]
fn escaped_constants_can_be_joined_and_spliced() {
    const CELL: Escaped = escaped!("px-3 [&>a]:mt-1");
    const LAST: Escaped = escaped!(<CELL> " " <marks::TAG>);
    const NONE: Escaped = escaped!("");

    let cx = &Scope::new();
    let row = html!(cx, td class=<LAST> title=(LAST) { (CELL) <NONE> });
    assert_eq!(
        row.render(),
        "<td class=\"px-3 [&amp;&gt;a]:mt-1 rounded px-1\" \
         title=\"px-3 [&amp;&gt;a]:mt-1 rounded px-1\">px-3 [&amp;&gt;a]:mt-1</td>",
    );
}

fn rendered(value: impl Render) -> String {
    let mut buf = gaud::Buffer::new();
    value.render_to(&mut buf);
    buf.into_string()
}

#[test]
fn padded_writes_what_the_format_does() {
    for width in [0, 1, 2, 3, 5, 19, 20, 21, 22, 40, 60] {
        for n in [0_i64, 5, -5, 42, -42, 999, 12345, i64::MAX, i64::MIN] {
            assert_eq!(rendered(Padded(n, width)), format!("{n:0width$}"));
        }
        for n in [0_u64, 7, 100, u64::MAX] {
            assert_eq!(rendered(Padded(n, width)), format!("{n:0width$}"));
        }
        assert_eq!(rendered(Padded(7_u8, width)), format!("{:0width$}", 7_u8));
        assert_eq!(rendered(Padded(-7_i8, width)), format!("{:0width$}", -7_i8));
    }
}

#[test]
fn fixed_writes_what_the_format_does() {
    let check = |value: f64, decimals: usize| {
        assert_eq!(
            rendered(Fixed(value, decimals)),
            format!("{value:.decimals$}"),
            "{value:?} with {decimals}",
        );
    };
    let edges = [
        0.0,
        -0.0,
        0.5,
        1.5,
        2.5,
        -2.5,
        0.125,
        0.375,
        1.005,
        2.675,
        0.045,
        -0.001,
        0.999,
        9.995,
        999.995,
        431.5,
        1e15,
        1e16,
        4.5e15,
        1e300,
        5e-324,
        f64::MAX,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1125899906842623.5,
        0.1 + 0.2,
        1.0 / 3.0,
    ];
    for decimals in 0..=17 {
        for value in edges {
            check(value, decimals);
        }
    }

    // A cheap generator, so that the test needs no dependency.
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..200_000 {
        let decimals = (next() % 7) as usize;
        // Whole numbers of some smaller unit, which is where the ties are.
        let unit = [1.0, 2.0, 4.0, 8.0, 10.0, 100.0, 1000.0, 1e6][(next() % 8) as usize];
        let value = (next() % 2_000_000) as f64 / unit - 500.0;
        check(value, decimals);
        // And any bits at all.
        check(f64::from_bits(next()), decimals);
        check((next() >> 11) as f64 / (1u64 << 30) as f64, decimals);
    }
    assert_eq!(rendered(Fixed(1.5_f32, 2)), "1.50");
    assert_eq!(rendered(Fixed(3_u32, 1)), "3.0");
}

#[test]
fn text_is_put_together_when_it_is_rendered() {
    #[component]
    fn link(cx: &Scope, href: LazyText, name: &str) -> Html {
        html!(cx, a href=(href) title=(href) { (name) })
    }

    const BASE: Escaped = escaped!("/user/");
    let cx = &Scope::new();
    let (id, tab) = (7, Some("a&b"));
    let page = html!(cx,
        @link(text!(<BASE> (id) @if let Some(tab) = tab { "?tab=" (tab) }), "Lyra")
        @let here = text!("#" (Padded(id, 3)));
        a href=(here) { (here) }
    );
    assert_eq!(
        page.render(),
        "<a href=\"/user/7?tab=a&amp;b\" title=\"/user/7?tab=a&amp;b\">Lyra</a>\
         <a href=\"#007\">#007</a>",
    );

    let name = String::from("Bon Bon");
    let greeting = text!("hi "(name));
    assert_eq!(rendered(greeting), "hi Bon Bon");
}

#[test]
fn text_takes_anything_with_a_display() {
    struct Page {
        name: String,
        at: std::net::Ipv4Addr,
    }

    let page = &Page {
        name: "a&b".to_owned(),
        at: std::net::Ipv4Addr::LOCALHOST,
    };
    let at: LazyText = text!("//" (page.at) "/" (page.name) "?" (7) (&page.at));
    assert_eq!(at.render(), "//127.0.0.1/a&amp;b?7127.0.0.1");
}

#[test]
fn calls_in_a_text_are_made_when_it_is_rendered() {
    use std::sync::atomic::{AtomicU32, Ordering};

    let calls = AtomicU32::new(0);
    let next = || calls.fetch_add(1, Ordering::Relaxed) + 1;
    let text = text!("n"(next()));
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    assert_eq!(rendered(text), "n1");
    assert_eq!(rendered(text), "n2");
}

#[test]
fn a_class_block_takes_an_if() {
    const CHIP: Escaped = escaped!("chip");
    let cx = &gaud::Scope::new();
    for (chosen, class) in [(true, "chip on wide"), (false, "chip off wide")] {
        let html = html!(cx, a class={ <CHIP> @if chosen { " on" } @else { " off" } " wide" } {});
        assert_eq!(html.render(), format!("<a class=\"{class}\"></a>"));
    }
}

#[test]
fn text_with_move_can_be_returned() {
    fn user(id: u32, tab: &str) -> impl gaud::Text + '_ {
        text!(move "/user/" (id) "?tab=" (tab))
    }

    #[component]
    fn link(cx: &Scope, href: LazyText, name: &str) -> Html {
        html!(cx, a href=(href) { (name) })
    }

    let cx = &Scope::new();
    let tab = "a&b";
    let href = user(7, tab);
    let page = html!(cx, a href=(user(7, tab)) { (href) } @link(&href, "Lyra"));
    assert_eq!(
        page.render(),
        "<a href=\"/user/7?tab=a&amp;b\">/user/7?tab=a&amp;b</a>\
         <a href=\"/user/7?tab=a&amp;b\">Lyra</a>",
    );
}

#[test]
fn a_buffer_converts_to_and_from_a_string() {
    let mut buf = gaud::Buffer::from(String::from("<p>"));
    buf.push_text("a < b");
    assert_eq!(String::from(buf), "<p>a &lt; b");
}

use gaud::{Html, Raw, Render, Scope, html};

#[test]
fn elements_and_text() {
    let cx = &Scope::new();
    let page = html!(cx,
        !DOCTYPE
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
    pub const TAG: &str = "rounded px-1";
}

#[test]
fn constants_are_joined_with_the_markup() {
    const CELL: &str = "px-3 py-2";
    const NOTE: &str = "a < b & \"c\"";
    const ID: &str = "total";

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

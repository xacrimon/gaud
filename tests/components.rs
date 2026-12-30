use gaud::{Buffer, Html, Render, html};
use std::cell::Cell;
use std::rc::Rc;

struct Item {
    id: u32,
    name: String,
    tags: Vec<String>,
}

fn badge(tag: &str) -> Html<'_> {
    html! { span.badge { (tag) } }
}

fn card(item: &Item) -> Html<'_> {
    html! {
        div.card id={ "i" (item.id) } {
            h2 { (item.name) }
            @for tag in &item.tags { (badge(tag)) }
        }
    }
}

fn panel<'a>(title: &'a str, body: Html<'a>) -> Html<'a> {
    html! { section { h1 { (title) } (body) } }
}

fn item() -> Item {
    Item {
        id: 7,
        name: "Lyra".into(),
        tags: vec!["a".into(), "b".into()],
    }
}

const CARD: &str = "<div class=\"card\" id=\"i7\"><h2>Lyra</h2>\
    <span class=\"badge\">a</span><span class=\"badge\">b</span></div>";

#[test]
fn functions_compose() {
    let item = item();
    let page = panel("Items", card(&item));
    assert_eq!(
        page.render(),
        format!("<section><h1>Items</h1>{CARD}</section>")
    );
}

#[test]
fn children_blocks() {
    let item = item();
    // `note` is moved into the outer template, the children only borrow it.
    let note = String::from("note");
    let page = html! {
        @panel("Outer") {
            @panel(&note) { (card(&item)) p { (note) } }
            @panel("Empty") {}
        }
    };
    assert_eq!(
        page.render(),
        format!(
            "<section><h1>Outer</h1><section><h1>note</h1>{CARD}<p>note</p></section>\
             <section><h1>Empty</h1></section></section>"
        ),
    );
}

#[test]
fn branches_have_one_type() {
    fn pick(big: bool, item: &Item) -> Html<'_> {
        if big { card(item) } else { badge(&item.name) }
    }
    let item = item();
    assert_eq!(pick(true, &item).render(), CARD);
    assert_eq!(
        pick(false, &item).render(),
        "<span class=\"badge\">Lyra</span>"
    );
}

#[test]
fn recursion() {
    struct Tree(u32, Vec<Tree>);
    fn tree(t: &Tree) -> Html<'_> {
        html! { li { (t.0) @if !t.1.is_empty() { ul { @for kid in &t.1 { (tree(kid)) } } } } }
    }
    let t = Tree(1, vec![Tree(2, vec![]), Tree(3, vec![Tree(4, vec![])])]);
    assert_eq!(
        tree(&t).render(),
        "<li>1<ul><li>2</li><li>3<ul><li>4</li></ul></li></ul></li>",
    );
}

#[test]
fn html_in_fields_and_dyn() {
    struct Layout<'a> {
        sidebar: Html<'a>,
        main: Html<'a>,
    }
    impl Render for Layout<'_> {
        fn render_to(&self, buf: &mut Buffer) {
            html! { aside { (self.sidebar) } main { (self.main) } }.render_to(buf);
        }
    }

    let item = item();
    let layout = Layout {
        sidebar: badge("side"),
        main: card(&item),
    };
    let parts: Vec<Box<dyn Render>> = vec![Box::new(layout), Box::new("<tail>")];
    let out = html! { @for part in &parts { (part) } }.render();
    assert_eq!(
        out,
        format!("<aside><span class=\"badge\">side</span></aside><main>{CARD}</main>&lt;tail&gt;"),
    );
}

#[test]
fn rendering_is_lazy_and_repeatable() {
    let calls = &Cell::new(0);
    let counter = html! { ({ calls.set(calls.get() + 1); calls.get() }) };
    assert_eq!(calls.get(), 0);
    let twice = html! { (counter) "," (counter.by_ref()) };
    assert_eq!(twice.render(), "1,2");
    assert_eq!(twice.render(), "3,4");
}

#[test]
fn owned_captures_are_dropped_once() {
    // Small enough to be stored inline.
    let small = Rc::new(String::from("small"));
    // Too large for that, so it's boxed.
    let large = [
        Rc::new(String::from("large")),
        Rc::default(),
        Rc::default(),
        Rc::default(),
        Rc::default(),
    ];

    let (s, l) = (small.clone(), large.clone());
    let inline = html! { (s) };
    let boxed = html! { @for part in &l { (part) } };
    assert_eq!(
        (Rc::strong_count(&small), Rc::strong_count(&large[0])),
        (2, 2)
    );

    let moved = panel("t", html! { (inline) (boxed) });
    assert_eq!(moved.render(), "<section><h1>t</h1>smalllarge</section>");
    drop(moved);
    assert_eq!(
        (Rc::strong_count(&small), Rc::strong_count(&large[0])),
        (1, 1)
    );
}

#[test]
fn over_aligned_captures() {
    #[derive(Clone, Copy)]
    #[repr(align(64))]
    struct Wide(u8);
    let wide = Wide(9);
    let page = html! { (wide.0) };
    assert_eq!(page.render(), "9");
}

#[test]
fn renders_into_an_existing_string() {
    let mut buf = Buffer::from_string(String::from("<!-- cached -->"));
    badge("x").render_to(&mut buf);
    assert_eq!(
        buf.into_string(),
        "<!-- cached --><span class=\"badge\">x</span>"
    );
}

use gaud::{Buffer, Html, Render, Scope, html, html_to};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

struct Item {
    id: u32,
    name: String,
    tags: Vec<String>,
}

fn badge<'a>(cx: &'a Scope, tag: &'a str) -> Html<'a> {
    html!(cx, span.badge { (tag) })
}

fn card<'a>(cx: &'a Scope, item: &'a Item) -> Html<'a> {
    html!(cx,
        div.card id={ "i" (item.id) } {
            h2 { (item.name) }
            @for tag in &item.tags { (badge(cx, tag)) }
        }
    )
}

fn panel<'a>(cx: &'a Scope, title: &'a str, body: Html<'a>) -> Html<'a> {
    html!(cx, section { h1 { (title) } (body) })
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
    let cx = &Scope::new();
    let item = item();
    let page = panel(cx, "Items", card(cx, &item));
    assert_eq!(
        page.render(),
        format!("<section><h1>Items</h1>{CARD}</section>")
    );
}

#[test]
fn children_blocks() {
    let cx = &Scope::new();
    let item = item();
    // `note` is moved into the outer template, the children only borrow it.
    let note = String::from("note");
    let page = html!(cx,
        @panel(cx, "Outer") {
            @panel(cx, &note) { (card(cx, &item)) p { (note) } }
            @panel(cx, "Empty") {}
        }
    );
    assert_eq!(
        page.render(),
        format!(
            "<section><h1>Outer</h1><section><h1>note</h1>{CARD}<p>note</p></section>\
             <section><h1>Empty</h1></section></section>"
        ),
    );
}

#[test]
fn components_can_borrow_what_only_lives_during_the_render() {
    let cx = &Scope::new();
    let page = html!(cx,
        @for n in 0..3 {
            @let label = format!("tag {n}");
            (badge(cx, &label))
            @panel(cx, &label) { (n) (badge(cx, &n.to_string())) }
        }
    );
    let one = |n| {
        format!(
            "<span class=\"badge\">tag {n}</span><section><h1>tag {n}</h1>{n}\
             <span class=\"badge\">{n}</span></section>"
        )
    };
    assert_eq!(page.render(), [one(0), one(1), one(2)].concat());
}

#[test]
fn branches_have_one_type() {
    fn pick<'a>(cx: &'a Scope, big: bool, item: &'a Item) -> Html<'a> {
        if big {
            card(cx, item)
        } else {
            badge(cx, &item.name)
        }
    }
    let cx = &Scope::new();
    let item = item();
    assert_eq!(pick(cx, true, &item).render(), CARD);
    assert_eq!(
        pick(cx, false, &item).render(),
        "<span class=\"badge\">Lyra</span>"
    );
}

#[test]
fn recursion() {
    struct Tree(u32, Vec<Tree>);
    fn tree<'a>(cx: &'a Scope, t: &'a Tree) -> Html<'a> {
        html!(cx, li { (t.0) @if !t.1.is_empty() { ul { @for kid in &t.1 { (tree(cx, kid)) } } } })
    }
    let cx = &Scope::new();
    let t = Tree(1, vec![Tree(2, vec![]), Tree(3, vec![Tree(4, vec![])])]);
    assert_eq!(
        tree(cx, &t).render(),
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
            html_to!(buf, aside { (self.sidebar) } main { (self.main) });
        }
    }

    let cx = &Scope::new();
    let item = item();
    let layout = Layout {
        sidebar: badge(cx, "side"),
        main: card(cx, &item),
    };
    let parts: Vec<Box<dyn Render + Send + Sync>> = vec![Box::new(layout), Box::new("<tail>")];
    let out = html!(cx, @for part in &parts { (part) }).render();
    assert_eq!(
        out,
        format!("<aside><span class=\"badge\">side</span></aside><main>{CARD}</main>&lt;tail&gt;"),
    );
}

#[test]
fn fragments_in_a_vec() {
    let cx = &Scope::new();
    let names = ["a", "b", "c"];
    let tabs: Vec<Html> = names.iter().map(|name| badge(cx, name)).collect();
    let out = html!(cx, nav { @for tab in &tabs { (tab) } }).render();
    assert_eq!(
        out,
        "<nav><span class=\"badge\">a</span><span class=\"badge\">b</span>\
         <span class=\"badge\">c</span></nav>",
    );
}

#[test]
fn rendering_is_lazy_and_repeatable() {
    let cx = &Scope::new();
    let calls = &AtomicU32::new(0);
    let counter = html!(cx, (calls.fetch_add(1, Ordering::Relaxed) + 1));
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    let twice = html!(cx, (counter) "," (cx.by_ref(&counter)));
    assert_eq!(twice.render(), "1,2");
    assert_eq!(twice.render(), "3,4");
}

#[test]
fn owned_captures_are_dropped_with_the_html() {
    let cx = &Scope::new();
    let small = Arc::new(String::from("small"));
    let large = [
        Arc::new(String::from("large")),
        Arc::default(),
        Arc::default(),
        Arc::default(),
    ];

    let (s, l) = (small.clone(), large.clone());
    let one = html!(cx, (s));
    let many = html!(cx, @for part in &l { (part) });
    assert_eq!(
        (Arc::strong_count(&small), Arc::strong_count(&large[0])),
        (2, 2)
    );

    // Both end up inside `nested`, and dropping it has to reach them.
    let nested = panel(cx, "t", html!(cx, (one)(many)));
    assert_eq!(nested.render(), "<section><h1>t</h1>smalllarge</section>");
    drop(nested);
    assert_eq!(
        (Arc::strong_count(&small), Arc::strong_count(&large[0])),
        (1, 1)
    );
}

#[test]
fn captures_of_any_size_and_alignment() {
    #[derive(Clone, Copy)]
    #[repr(align(64))]
    struct Wide(u8);

    let cx = &Scope::new();
    let wide = Wide(9);
    let big = [7u64; 100];
    let small = html!(cx, (1u8));
    let aligned = html!(cx, (wide.0));
    let large = html!(cx, (big.iter().sum::<u64>()));
    assert_eq!(html!(cx, (small)(aligned)(large)).render(), "19700");
}

#[test]
fn scope_grows_and_resets() {
    let mut scope = Scope::with_capacity(64);
    let numbers: Vec<u64> = (0..2000).collect();
    for _ in 0..3 {
        let cx = &scope;
        let parts: Vec<Html> = numbers.iter().map(|n| html!(cx, (n) ",")).collect();
        let out = html!(cx, @for part in &parts { (part) }).render();
        assert_eq!(
            out.len(),
            numbers
                .iter()
                .map(|n| n.to_string().len() + 1)
                .sum::<usize>()
        );
        scope.reset();
    }
}

#[test]
fn renders_into_an_existing_string() {
    let cx = &Scope::new();
    let mut buf = Buffer::from_string(String::from("<!-- cached -->"));
    badge(cx, "x").render_to(&mut buf);
    assert_eq!(
        buf.into_string(),
        "<!-- cached --><span class=\"badge\">x</span>"
    );
}

#[test]
fn writing_into_a_buffer() {
    fn row(buf: &mut Buffer, cx: &Scope, n: &str) -> Result<(), std::num::ParseIntError> {
        html_to!(buf, tr { td { (n.parse::<u32>()?) } td { (badge(cx, n)) } });
        Ok(())
    }
    let cx = &Scope::new();
    let mut buf = Buffer::new();
    row(&mut buf, cx, "4").unwrap();
    assert!(row(&mut buf, cx, "x").is_err());
    assert_eq!(
        buf.into_string(),
        "<tr><td>4</td><td><span class=\"badge\">4</span></td></tr><tr><td>",
    );
}

#[test]
fn async_components_are_send() {
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    async fn title() -> String {
        std::future::ready(()).await;
        String::from("Async")
    }

    // Takes a fragment, awaits something and wraps the fragment in more HTML.
    async fn section<'a>(cx: &'a Scope, body: Html<'a>) -> Html<'a> {
        let title = title().await;
        html!(cx, section { h1 { (title) } (body) })
    }

    fn assert_send<T: Send>(value: T) -> T {
        value
    }

    let page = assert_send(async {
        let scope = Scope::new();
        let cx = &scope;
        let inner = html!(cx, p { "hi" (1) });
        let outer = section(cx, section(cx, inner).await).await;
        outer.render()
    });

    let mut page = pin!(page);
    let mut context = Context::from_waker(Waker::noop());
    let Poll::Ready(page) = page.as_mut().poll(&mut context) else {
        panic!("nothing in here waits")
    };
    assert_eq!(
        page,
        "<section><h1>Async</h1><section><h1>Async</h1><p>hi1</p></section></section>",
    );
}

#[test]
fn scope_is_shared_between_threads() {
    let per_thread = if cfg!(miri) { 50 } else { 5000 };
    let scope = Scope::with_capacity(64);
    let cx = &scope;

    let fragments: Vec<Vec<Html>> = std::thread::scope(|threads| {
        let handles: Vec<_> = (0..4u32)
            .map(|t| {
                threads.spawn(move || (0..per_thread).map(|i| html!(cx, (t) "-" (i))).collect())
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .collect()
    });

    // If two threads were ever handed the same memory, one of these has the
    // numbers of the other.
    for (t, fragments) in fragments.iter().enumerate() {
        for (i, fragment) in fragments.iter().enumerate() {
            assert_eq!(fragment.render(), format!("{t}-{i}"));
        }
    }
}

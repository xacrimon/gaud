use gaud::{Buffer, Context, Html, Node, Render, RenderExt, Scope, component, html, html_to};
use std::fmt::Display;
use std::sync::atomic::{AtomicU32, Ordering};

struct Item {
    id: u32,
    name: String,
    tags: Vec<String>,
}

fn item() -> Item {
    Item {
        id: 7,
        name: "Lyra <3".to_owned(),
        tags: vec!["a".to_owned(), "b".to_owned()],
    }
}

const CARD: &str = "<div class=\"card\" id=\"i7\"><h2>Lyra &lt;3</h2>\
                    <span class=\"badge\">a</span><span class=\"badge\">b</span></div>";

#[component]
fn badge(cx: &Scope, tag: &str) -> Html {
    html! { cx, span.badge { (tag) } }
}

#[component]
fn card(cx: &Scope, item: &Item) -> Html {
    html! {
        cx,
        div.card id={ "i" (item.id) } {
            h2 { (item.name) }
            @for tag in &item.tags { @badge(tag) }
        }
    }
}

#[component]
fn panel(cx: &Scope, title: &str, body: Html) -> Html {
    html! { cx, section { h1 { (title) } (body) } }
}

/// A component with a doc comment and nothing dynamic in it.
#[component]
fn rule(cx: &Scope) -> Html {
    html! { cx, hr; }
}

mod ui {
    use gaud::{Html, Scope, component, html};

    #[component]
    pub fn frame(cx: &Scope, note: Option<Html>, body: Html) -> Html {
        html! {
        cx,
            div.frame {
                @if let Some(note) = &note { small { (note) } }
                (body)
            }
        }
    }

    #[component]
    pub(crate) fn list(cx: &Scope, rows: &[Html<'_>]) -> Html {
        html! { cx, ul { @for row in rows { li { (row) } } } }
    }
}

#[test]
fn both_forms_render_the_same() {
    let cx = &Scope::new();
    let item = item();
    let item = &item;
    assert_eq!(card(cx, item).render(), CARD);
    assert_eq!(html!(cx, @card(item)).render(), CARD);
    assert_eq!(html!(cx, (card(cx, item))).render(), CARD);
    assert_eq!(rule(cx).render(), "<hr>");
    assert_eq!(html!(cx, @rule() @rule() (1)).render(), "<hr><hr>1");
    assert_eq!(
        html!(&Scope::new(), @badge("x") (1)).render(),
        "<span class=\"badge\">x</span>1"
    );
}

#[test]
fn children() {
    let cx = &Scope::new();
    let item = item();
    let item = &item;
    let page = html!(cx,
        @panel("Outer") {
            @panel(&item.name) { @card(item) p { (item.id) } }
            @panel("Lone") { @badge("x") }
            @panel("Empty") {}
            @panel("Given", badge(cx, "y"))
            @ui::frame(None) { "b" }
        }
    );
    assert_eq!(
        page.render(),
        format!(
            "<section><h1>Outer</h1><section><h1>Lyra &lt;3</h1>{CARD}<p>7</p></section>\
             <section><h1>Lone</h1><span class=\"badge\">x</span></section>\
             <section><h1>Empty</h1></section>\
             <section><h1>Given</h1><span class=\"badge\">y</span></section>\
             <div class=\"frame\">b</div></section>"
        ),
    );
}

#[test]
fn the_html_of_a_component_renders_more_than_once() {
    let cx = &Scope::new();
    let page = panel(cx, "t", badge(cx, "x"));
    let expected = "<section><h1>t</h1><span class=\"badge\">x</span></section>";
    assert_eq!(page.render(), expected);
    assert_eq!(page.render(), expected);
    let twice = html!(cx, (page)(page.by_ref()));
    assert_eq!(twice.render(), format!("{expected}{expected}"));
}

#[test]
fn optional_and_listed_fragments() {
    let cx = &Scope::new();
    let with = ui::frame(cx, Some(html!(cx, "n"(1))), badge(cx, "x"));
    assert_eq!(
        with.render(),
        "<div class=\"frame\"><small>n1</small><span class=\"badge\">x</span></div>",
    );
    let rows = [badge(cx, "a"), html!(cx, (2))];
    let rows = &rows;
    let expected = "<ul><li><span class=\"badge\">a</span></li><li>2</li></ul>";
    assert_eq!(ui::list(cx, rows).render(), expected);
    assert_eq!(html!(cx, @ui::list(rows)).render(), expected);
}

static CALLS: AtomicU32 = AtomicU32::new(0);

#[component]
fn counted(cx: &Scope, label: String, tags: Vec<String>) -> Html {
    let nth = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
    let shout = label.to_uppercase();
    html! { cx, (nth) ":" (shout) @for tag in &tags { "," (tag) } }
}

#[test]
fn statements_run_once_when_the_component_is_called() {
    let cx = &Scope::new();
    let html = counted(cx, "a".to_owned(), vec!["x".to_owned()]);
    // Making the `Html` ran them, and rendering doesn't run them again.
    assert_eq!(CALLS.load(Ordering::Relaxed), 1);
    assert_eq!(html.render(), "1:A,x");
    assert_eq!(html.render(), "1:A,x");
    let in_place = html!(cx, @counted("b".to_owned(), Vec::new()));
    assert_eq!(CALLS.load(Ordering::Relaxed), 1);
    assert_eq!(in_place.render(), "2:B");
    assert_eq!(in_place.render(), "3:B");
}

/// This has no statements, but what it's given can't be handed out twice.
#[component]
fn joined(cx: &Scope, words: Vec<String>, end: String) -> Html {
    html!(cx, @for word in &words { (word) " " } (end))
}

/// What's in the template is still run every time it's rendered.
#[component]
fn numbered(cx: &Scope, calls: &AtomicU32) -> Html {
    html!(cx, "n"(calls.fetch_add(1, Ordering::Relaxed)))
}

#[test]
fn a_component_without_statements_works_as_before() {
    let cx = &Scope::new();
    let html = joined(cx, vec!["a".to_owned(), "b".to_owned()], "c".to_owned());
    assert_eq!(html.render(), "a b c");
    assert_eq!(html.render(), "a b c");
    assert_eq!(
        html!(cx, @joined(vec!["a".to_owned()], String::new())).render(),
        "a ",
    );

    let calls = AtomicU32::new(0);
    let html = numbered(cx, &calls);
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    assert_eq!(html.render(), "n0");
    assert_eq!(html.render(), "n1");
}

#[component]
fn status(cx: &Scope, code: u16, mut retries: u8) -> Html {
    if code == 404 {
        return html! { cx, b { "missing" } };
    }
    retries += 1;
    match code {
        200 => html! { cx, "ok" },
        500..=599 => {
            let class = if retries > 2 { "fatal" } else { "error" };
            html! { cx, i class=(class) { (code) } }
        }
        _ if code < 200 => badge(cx, "early"),
        _ => {
            html! { cx, (code) " after " (retries) @rule() }
        }
    }
}

#[test]
fn the_body_can_branch_and_return_early() {
    let cx = &Scope::new();
    let all = html!(cx,
        @status(404, 0) "|" @status(200, 0) "|" @status(503, 2) "|"
        @status(503, 0) "|" @status(100, 0) "|" @status(302, 4)
    );
    assert_eq!(
        all.render(),
        "<b>missing</b>|ok|<i class=\"fatal\">503</i>|<i class=\"error\">503</i>|\
         <span class=\"badge\">early</span>|302 after 5<hr>",
    );
    assert_eq!(status(cx, 503, 2).render(), "<i class=\"fatal\">503</i>");
}

#[component]
fn tree(cx: &Scope, depth: u32) -> Html {
    html! {
        cx,
        ul {
            li { (depth) }
            @if depth > 0 { @tree(depth - 1) }
        }
    }
}

#[component]
fn summary<'i, T: Display + Send + Sync>(
    cx: &Scope,
    items: &'i [Item],
    pick: fn(&Item) -> &str,
    extra: T,
) -> Html {
    // The scope is there for making an `Html` to hold on to.
    let first = items.first().map(|item| card(cx, item));
    html! {
        cx,
        @if let Some(first) = &first { (first) }
        @for item in items { (pick(item)) "," }
        (extra)
    }
}

#[test]
fn recursion_lifetimes_and_generics() {
    let cx = &Scope::new();
    assert_eq!(
        tree(cx, 2).render(),
        "<ul><li>2</li><ul><li>1</li><ul><li>0</li></ul></ul></ul>",
    );
    let items = [item()];
    let items = &items[..];
    let page = html!(cx, @summary(items, |item| &item.name, 5u8) @summary(&[], |_| "", "x"));
    assert_eq!(page.render(), format!("{CARD}Lyra &lt;3,5x"));
}

#[test]
fn a_lifetime_that_cant_be_shortened_can_be_named() {
    use std::sync::Mutex;

    struct Log<'l>(Mutex<Vec<&'l str>>);

    #[component]
    fn twice<'l>(cx: &Scope, log: &Log<'l>, body: &Html) -> Html {
        html!(cx, (log.0.lock().unwrap().len())(body)(body))
    }

    #[component]
    fn owned<'l>(cx: &Scope, log: &Log<'l>, body: Html) -> Html {
        html!(cx, (log.0.lock().unwrap().len())(body))
    }

    let cx = &Scope::new();
    let log = &Log(Mutex::new(vec!["x"]));
    let body = html!(cx, (2));
    assert_eq!(twice(cx, log, &body).render(), "122");
    assert_eq!(html!(cx, @twice(log) { (3) }).render(), "133");
    assert_eq!(owned(cx, log, body).render(), "12");
    assert_eq!(html!(cx, @owned(log) { (3) }).render(), "13");
}

struct App {
    scope: Scope,
    user: String,
}

impl Context for App {
    fn scope(&self) -> &Scope {
        &self.scope
    }
}

#[component]
fn greeting(cx: &App, item: &Item) -> Html {
    let greeting = format!("Hi {}", cx.user);
    html! { cx, p { (greeting) } @card(item) @signature() }
}

#[component]
fn signature(app: &App) -> Html {
    html! { app, small { (app.user) } }
}

#[test]
fn an_application_brings_its_own_context() {
    let cx = &App {
        scope: Scope::new(),
        user: "Bon Bon".to_owned(),
    };
    let item = item();
    let item = &item;
    let expected = format!("<p>Hi Bon Bon</p>{CARD}<small>Bon Bon</small>");
    assert_eq!(greeting(cx, item).render(), expected);
    assert_eq!(html!(cx, @greeting(item)).render(), expected);
    // What only needs a scope takes the one in the context.
    assert_eq!(
        html!(cx, @badge("x") (cx.user)).render(),
        "<span class=\"badge\">x</span>Bon Bon"
    );
}

struct Table {
    rows: Vec<Item>,
}

impl Table {
    #[component]
    fn row(&self, cx: &Scope, index: usize) -> Html {
        let item = &self.rows[index];
        html! { cx, tr { td { (index) } td { (item.name) } } }
    }

    #[component]
    fn all(&self, cx: &Scope) -> Html {
        html! { cx, table { @for index in 0..self.rows.len() { @self.row(index) } } }
    }

    #[component]
    fn around(&self, cx: &Scope, body: &Html) -> Html {
        html!(cx, table title=(self.rows.len()) { (body) })
    }

    #[component]
    fn last(self, cx: &Scope) -> Html {
        html!(cx, @if let Some(item) = self.rows.last() { (item.name) })
    }
}

#[test]
fn methods() {
    let cx = &Scope::new();
    let table = &Table { rows: vec![item()] };
    let expected = "<table><tr><td>0</td><td>Lyra &lt;3</td></tr></table>";
    assert_eq!(table.all(cx).render(), expected);
    assert_eq!(html!(cx, @table.all()).render(), expected);
    assert_eq!(
        table.row(cx, 0).render(),
        "<tr><td>0</td><td>Lyra &lt;3</td></tr>"
    );
    assert_eq!(
        html!(cx, @table.around { @table.row(0) }).render(),
        "<table title=\"1\"><tr><td>0</td><td>Lyra &lt;3</td></tr></table>",
    );

    let last = Table { rows: vec![item()] }.last(cx);
    assert_eq!(last.render(), last.render());
    let table = || Table { rows: vec![item()] };
    let given = html!(cx, @let table = table(); (table.last(cx)));
    assert_eq!(given.render(), "Lyra &lt;3");
}

/// The block of each of these goes somewhere else in the template.
mod blocks {
    use gaud::{Html, Scope, component, html};
    use std::fmt::Display;

    #[component]
    pub fn first(cx: &Scope, block: &Html) -> Html {
        html!(cx, (block) hr;)
    }

    #[component]
    pub fn last(cx: &Scope, n: u32, block: Option<Html>) -> Html {
        html!(cx, (n)(block))
    }

    #[component]
    pub fn only(cx: &Scope, block: Html) -> Html {
        html!(cx, (block))
    }

    #[component]
    pub fn before_a_value(cx: &Scope, n: u32, block: &Html) -> Html {
        html!(cx, p { (block) } (n))
    }

    #[component]
    pub fn twice(cx: &Scope, block: &Html) -> Html {
        html!(cx, i { (block) } b { (block) })
    }

    #[component]
    pub fn if_wide(cx: &Scope, wide: bool, block: &Html) -> Html {
        html!(cx, @if wide { div { (block) } } @else { (block) })
    }

    #[component]
    pub fn after_a_statement(cx: &Scope, n: u32, block: Html) -> Html {
        let n = n + 1;
        html!(cx, (n) p { (block) })
    }

    #[component]
    pub fn after_a_let(cx: &Scope, n: u32, block: &Html) -> Html {
        html!(cx, @let n = n + 1; (n) p { (block) })
    }

    #[component]
    pub fn generic<T: Display + Send + Sync>(cx: &Scope, value: &T, block: &Html) -> Html {
        html!(cx, (value) p { (block) })
    }

    #[component]
    pub fn early(cx: &Scope, wide: bool, block: &Html) -> Html {
        if !wide {
            return html!(cx, "narrow");
        }
        html!(cx, p { (block) })
    }
}

#[test]
fn a_block_goes_where_the_template_puts_it() {
    let cx = &Scope::new();
    let n = 7;
    let page = html!(cx,
        @blocks::first { (n) } "|"
        @blocks::last(1) { (n) } "|"
        @blocks::only { (n) "!" } "|"
        @blocks::before_a_value(1) { (n) } "|"
        @blocks::twice { (n) } "|"
        @blocks::if_wide(true) { (n) } @blocks::if_wide(false) { (n) } "|"
        @blocks::after_a_statement(1) { (n) } "|"
        @blocks::after_a_let(1) { (n) } "|"
        @blocks::generic(&"x") { (n) } @blocks::generic(&1) { (n) } "|"
        @blocks::early(true) { (n) } @blocks::early(false) { (n) } "|"
        @blocks::only { @blocks::last(2) { @blocks::twice { (n) } } }
    );
    assert_eq!(
        page.render(),
        "7<hr>|17|7!|<p>7</p>1|<i>7</i><b>7</b>|<div>7</div>7|2<p>7</p>|2<p>7</p>|\
         x<p>7</p>1<p>7</p>|<p>7</p>narrow|2<i>7</i><b>7</b>",
    );

    // The same goes for blocks that are given as a value, and for those of
    // a component that's called for its `Html`.
    let block = || html!(cx, (n));
    assert_eq!(
        html!(cx, @blocks::first(&block()) @blocks::last(1, None) @blocks::only(block())).render(),
        "7<hr>17",
    );
    let block = block();
    assert_eq!(blocks::first(cx, &block).render(), "7<hr>");
    let last = blocks::last(cx, 1, Some(html!(cx, (n))));
    assert_eq!((last.render(), last.render()), ("17".into(), "17".into()));
}

#[component]
async fn loaded(cx: &Scope, id: u32, body: Html) -> Html {
    let name = std::future::ready(format!("user {id}")).await;
    html! { cx, article { h1 { (name) } (body) } }
}

#[test]
fn async_components_give_an_html_to_await() {
    fn assert_send<T: Send>(value: T) -> T {
        value
    }
    let cx = &Scope::new();
    let future = assert_send(async {
        let inner = loaded(cx, 1, badge(cx, "x")).await;
        loaded(cx, 2, inner).await.render()
    });
    let out = std::pin::pin!(future)
        .as_mut()
        .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()));
    let std::task::Poll::Ready(out) = out else {
        panic!("nothing in it waits");
    };
    assert_eq!(
        out,
        "<article><h1>user 2</h1><article><h1>user 1</h1>\
         <span class=\"badge\">x</span></article></article>",
    );
}

#[test]
fn the_html_of_a_component_is_send() {
    fn assert_send<T: Send + Sync>(_: &T) {}
    let cx = &Scope::new();
    let item = item();
    let page = panel(cx, "t", card(cx, &item));
    assert_send(&page);
    std::thread::scope(|threads| {
        threads.spawn(|| assert_eq!(page.render().len(), 29 + CARD.len()));
    });
}

struct Money(u32);

impl Render for Money {
    fn render_to(&self, buf: &mut Buffer) {
        html_to!(buf, span.money { (self.0 / 100) "." (self.0 % 100) });
    }
}

#[test]
fn a_type_renders_itself_with_html_to() {
    let cx = &Scope::new();
    assert_eq!(
        html!(cx, (Money(1250))).render(),
        "<span class=\"money\">12.50</span>",
    );
}

/// The return type is the only place this module names `Html`, which has to
/// count as a use of the import.
mod names_html_only_as_what_it_returns {
    #![deny(unused_imports)]

    use gaud::{Html, Scope, component, html};

    #[component]
    pub fn rule(cx: &Scope) -> Html {
        html!(cx, hr;)
    }
}

/// The same goes for the macro, in a component that's rendered around a block.
mod uses_html_only_around_a_block {
    #![deny(unused_imports)]

    use gaud::{Html, Scope, component, html};

    #[component]
    pub fn quote(cx: &Scope, body: &Html) -> Html {
        html!(cx, q { (body) })
    }
}

#[test]
fn the_return_type_is_a_use_of_the_import() {
    let cx = &Scope::new();
    assert_eq!(
        names_html_only_as_what_it_returns::rule(cx).render(),
        "<hr>"
    );
    assert_eq!(
        html!(cx, @uses_html_only_around_a_block::quote { (1) }).render(),
        "<q>1</q>",
    );
}

#[test]
fn a_block_fills_an_optional_last_parameter() {
    #[component]
    fn row(cx: &Scope, name: &str, action: Option<Html>) -> Html {
        html!(cx, li { (name) @if let Some(action) = &action { " " (action) } })
    }

    let cx = &Scope::new();
    let page = html!(cx,
        @row("a") { button { "x" } }
        @row("b", None)
        @row("c", Some(html!(cx, i { "y" })))
    );
    assert_eq!(
        page.render(),
        "<li>a <button>x</button></li><li>b</li><li>c <i>y</i></li>",
    );
}

#[test]
fn markup_is_taken_by_reference() {
    #[component]
    fn card(cx: &Scope, title: &str, note: Option<&Html>, body: &Html) -> Html {
        html!(cx, section { h2 { (title) } @if let Some(note) = note { small { (note) } } (body) })
    }

    #[component]
    fn list(cx: &Scope, foot: Option<&Html>) -> Html {
        html!(cx, ul { @if let Some(foot) = foot { li { (foot) } } })
    }

    let cx = &Scope::new();
    let note = Some(html!(cx, i { "new" }));
    let body = html!(cx, p { "text" });
    // Both are used twice, and the block is one that's borrowed as well.
    let page = html!(cx,
        @card("a", note.as_ref(), &body)
        @card("b", note.as_ref()) { (body) "!" }
        @list() { "end" }
        @list(None)
    );
    assert_eq!(
        page.render(),
        "<section><h2>a</h2><small><i>new</i></small><p>text</p></section>\
         <section><h2>b</h2><small><i>new</i></small><p>text</p>!</section>\
         <ul><li>end</li></ul><ul></ul>",
    );
}

#[test]
fn a_node_is_text_or_markup() {
    #[component]
    fn row(cx: &Scope, name: Node, cells: &[Node]) -> Html {
        html!(cx, tr { th { (name) } @for cell in cells { td { (cell) } } })
    }

    let cx = &Scope::new();
    let link = html!(cx, a href="/x" { "x" });
    let name = String::from("a & b");
    let page = html!(cx,
        @let name = &name;
        @row(name, &[&7, &"text", &link, &html!(cx, b { (name) })])
        @row(&link, &[])
    );
    assert_eq!(
        page.render(),
        "<tr><th>a &amp; b</th><td>7</td><td>text</td><td><a href=\"/x\">x</a></td>\
         <td><b>a &amp; b</b></td></tr><tr><th><a href=\"/x\">x</a></th></tr>",
    );
}

#[test]
fn a_node_and_a_str_render_to_a_string() {
    let cx = &Scope::new();
    let link = html!(cx, a { "x" });
    let nodes: [Node; 3] = [&7, &"a & b", &link];
    assert_eq!(
        nodes.map(|node| node.render()),
        ["7", "a &amp; b", "<a>x</a>"]
    );
    assert_eq!("a & b".render(), "a &amp; b");
}

#[test]
fn a_component_with_only_a_block_needs_no_parentheses() {
    #[component]
    fn list(cx: &Scope, items: &Html) -> Html {
        html!(cx, ul { (items) })
    }

    let cx = &Scope::new();
    let page = html!(cx, @list { li { "a" } } @list {});
    assert_eq!(page.render(), "<ul><li>a</li></ul><ul></ul>");
}

#[test]
fn a_template_can_reuse_the_name_of_the_context() {
    #[component]
    fn item(cx: &Scope, n: u32) -> Html {
        html!(cx, li { (n) })
    }

    #[component]
    fn list(cx: &Scope) -> Html {
        html!(cx, @for cx in 1..3 { @item(cx) } @let cx = "end"; (cx))
    }

    let cx = &Scope::new();
    assert_eq!(html!(cx, @list()).render(), "<li>1</li><li>2</li>end");
}

#[test]
fn generic_parameters_are_kept() {
    #[component]
    fn cell<'a, 'b: 'a, T: Display + Send + Sync, const N: usize>(
        cx: &Scope,
        value: &'a T,
        name: &'b str,
        ns: [u8; N],
    ) -> Html
    where
        [u8; N]: Default,
    {
        html!(cx, (value)(name)(N)(ns.len()))
    }

    let cx = &Scope::new();
    let page = html!(cx, @cell(&1.5, "a", [0; 3]));
    assert_eq!(page.render(), "1.5a33");
}

#[test]
fn a_method_can_change_the_self_it_takes() {
    struct Title(String);

    impl Title {
        #[component]
        fn shout(mut self, cx: &Scope) -> Html {
            self.0.push('!');
            html!(cx, h1 { (self.0) })
        }
    }

    let cx = &Scope::new();
    let page = html!(cx, @let title = Title("Hi".to_owned()); @title.shout());
    assert_eq!(page.render(), "<h1>Hi!</h1>");
    assert_eq!(Title("Hi".to_owned()).shout(cx).render(), "<h1>Hi!</h1>");
}

#[test]
fn parameters_can_be_patterns_and_impl_traits() {
    #[component]
    fn sum(
        cx: &Scope,
        mut label: String,
        _: u32,
        (a, b): (u32, u32),
        add: impl Fn(u32, u32) -> u32 + Send + Sync,
    ) -> Html {
        label.push(':');
        html!(cx, (label) " " (add(a, b)))
    }

    #[component]
    fn named(cx: &Scope, name: std::borrow::Cow<'cx, str>) -> Html {
        html!(cx, b { (name) })
    }

    let cx = &Scope::new();
    let offset = 10;
    let page = html!(cx,
        @sum("sum".to_owned(), 0, (1, 2), |a, b| a + b + offset)
        @named("Lyra".into())
    );
    assert_eq!(page.render(), "sum: 13<b>Lyra</b>");
}

#[component]
fn maybe(cx: &Scope, name: Option<&str>) -> Option<Html> {
    let name = name?;
    Some(html!(cx, b { (name) }))
}

#[component]
fn maybe_around(cx: &Scope, shown: bool, body: &Html) -> Option<Html> {
    shown.then(|| html!(cx, i { (body) }))
}

#[component]
fn parsed(cx: &Scope, text: &str) -> Result<Html, std::num::ParseIntError> {
    let n: u32 = text.parse()?;
    Ok(html!(cx, b { (n) }))
}

#[component]
fn sum(cx: &Scope, texts: &[&str]) -> Result<Html, std::num::ParseIntError> {
    let first = parsed(cx, texts[0])?;
    let all = texts
        .iter()
        .map(|text| parsed(cx, text))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(html!(cx,
        (first)
        @for one in &all { (one) }
        @match parsed(cx, "x") {
            Ok(one) => (one),
            Err(_) => "?",
        }
    ))
}

#[test]
fn a_component_can_have_nothing_to_show() {
    let cx = &Scope::new();
    let page = html!(cx,
        @maybe(Some("a")) @maybe(None)
        @maybe_around(true) { "b" } @maybe_around(false) { "c" }
    );
    assert_eq!(page.render(), "<b>a</b><i>b</i>");
    assert!(maybe(cx, None).is_none());
    assert_eq!(maybe(cx, Some("a")).unwrap().render(), "<b>a</b>");
}

#[test]
fn a_component_can_fail() {
    let cx = &Scope::new();
    assert_eq!(
        sum(cx, &["1", "2"]).unwrap().render(),
        "<b>1</b><b>1</b><b>2</b>?"
    );
    assert!(sum(cx, &["1", "two"]).is_err());
}

type Maybe<'a> = Option<Html<'a>>;

#[component]
fn maybe_by_alias(cx: &Scope, shown: bool) -> Maybe<'cx> {
    shown.then(|| html!(cx, u { "a" }))
}

#[test]
fn an_option_can_be_an_alias() {
    let cx = &Scope::new();
    let page = html!(cx, @maybe_by_alias(true) @maybe_by_alias(false));
    assert_eq!(page.render(), "<u>a</u>");
}

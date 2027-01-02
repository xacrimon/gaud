use gaud::{Attrs, Escaped, Html, Scope, attrs, component, escaped, html};

const REL: Escaped = escaped!("next");

#[component]
fn cell(cx: &Scope, attrs: Attrs, content: &Html) -> Html {
    html!(cx, td.cell ..attrs { (content) })
}

#[component]
fn field(cx: &Scope, name: &str, attrs: Attrs) -> Html {
    html!(cx, input class={ "field " (name) } type="text" name=(name) ..attrs;)
}

#[component]
fn bare(cx: &Scope, attrs: Attrs) -> Html {
    html!(cx, hr ..attrs;)
}

#[component]
fn shout(cx: &Scope, text: &str, attrs: Attrs, body: Html) -> Html {
    let text = text.to_uppercase();
    html!(cx, p ..attrs { (text) (body) })
}

#[component]
fn outer(cx: &Scope, attrs: Attrs, content: &Html) -> Html {
    html!(cx, @cell[.outer ..attrs data-outer] { (content) })
}

#[component]
fn either(cx: &Scope, big: bool, attrs: Attrs) -> Html {
    if big {
        return html!(cx, h1 ..attrs { "big" });
    }
    html!(cx, h2 ..attrs { "small" })
}

struct Table {
    name: &'static str,
}

impl Table {
    #[component]
    fn row(&self, cx: &Scope, attrs: Attrs, content: &Html) -> Html {
        html!(cx, tr data-table=(self.name) ..attrs { (content) })
    }
}

#[test]
fn element_takes_a_spread() {
    let cx = &Scope::new();
    let (on, id) = (true, 7);
    let set = attrs!(.field.on[on].off[!on] #main type="text" name={ "task-" (id) } required);
    let page = html!(cx, input.wide ..set disabled;);
    assert_eq!(
        page.render(),
        "<input class=\"wide field on\" id=\"main\" type=\"text\" name=\"task-7\" required disabled>",
    );
}

#[test]
fn class_is_only_there_if_spread() {
    let cx = &Scope::new();
    let on = false;
    let (none, off, some) = (attrs!(), attrs!(.on[on] title="x"), attrs!(.a.b));
    assert_eq!(html!(cx, hr ..none;).render(), "<hr>");
    assert_eq!(html!(cx, hr ..off;).render(), "<hr title=\"x\">");
    assert_eq!(html!(cx, hr ..some;).render(), "<hr class=\"a b\">");
    assert_eq!(
        html!(cx, hr ..none ..some ..off;).render(),
        "<hr class=\"a b\" title=\"x\">"
    );
}

#[test]
fn classes_join_a_class_attribute() {
    let cx = &Scope::new();
    let extra = Some("x");
    let set = attrs!(class="a" title="t");
    let more = attrs!(class = [extra]..set);
    assert_eq!(
        html!(cx, p class={ "own " (1) } ..more {}).render(),
        "<p class=\"own 1 x a\" title=\"t\"></p>",
    );
    assert_eq!(
        html!(cx, p ..(attrs!(class={ "a" "b" })) {}).render(),
        "<p class=\"ab\"></p>"
    );
}

#[test]
fn classes_join_an_optional_class() {
    let cx = &Scope::new();
    let (none, some) = (None::<&str>, Some("own"));
    let (empty, set) = (attrs!(title = "t"), attrs!(.a));
    assert_eq!(
        html!(cx, p class=[none] ..empty {}).render(),
        "<p title=\"t\"></p>"
    );
    assert_eq!(
        html!(cx, p class=[some] ..empty {}).render(),
        "<p class=\"own\" title=\"t\"></p>"
    );
    assert_eq!(
        html!(cx, p class=[none] ..set {}).render(),
        "<p class=\"a\"></p>"
    );
    assert_eq!(
        html!(cx, p id="x" class=[some] ..set {}).render(),
        "<p id=\"x\" class=\"own a\"></p>"
    );
}

#[test]
fn a_value_can_have_a_condition() {
    let cx = &Scope::new();
    let (yes, no, n) = (true, false, 3);
    let page = html!(cx,
        a aria-current="true"[yes] title="t"[no] data-n=(n)[yes] data-m={ "m" (n) }[no] rel=<REL>[yes] {}
    );
    assert_eq!(
        page.render(),
        "<a aria-current=\"true\" data-n=\"3\" rel=\"next\"></a>"
    );

    let (off, on, set) = (
        attrs!(class="own"[no] id="i"[yes]),
        attrs!(class = "own"[yes]),
        attrs!(.a),
    );
    assert_eq!(html!(cx, p..off {}).render(), "<p id=\"i\"></p>");
    assert_eq!(
        html!(cx, p class="x"[no] ..off {}).render(),
        "<p id=\"i\"></p>"
    );
    assert_eq!(
        html!(cx, p class="x"[no] ..set {}).render(),
        "<p class=\"a\"></p>"
    );
    assert_eq!(
        html!(cx, p class="x"[yes] ..on {}).render(),
        "<p class=\"x own\"></p>"
    );
}

#[test]
fn a_value_can_be_one_of_several() {
    let cx = &Scope::new();
    let render = |hot: bool, n: u8| {
        html!(cx,
            p.base.@if hot { "red" } @else { "blue" }.@match n { 0 => "none", _ => "some" }.end[hot]
                #@if hot { "h" } @else { "c" }
                title=@if hot { "hot " (n) } @else { "cold" } {}
        )
        .render()
    };
    assert_eq!(
        render(true, 0),
        "<p class=\"base red none end\" id=\"h\" title=\"hot 0\"></p>"
    );
    assert_eq!(
        render(false, 1),
        "<p class=\"base blue some\" id=\"c\" title=\"cold\"></p>"
    );
    let hot = true;
    let set = attrs!(.@if hot { "a" } @else { "b" });
    assert_eq!(html!(cx, p..set {}).render(), "<p class=\"a\"></p>");
}

#[test]
fn values_are_escaped() {
    let cx = &Scope::new();
    let (class, title) = ("a\"b", "<t>");
    let set = attrs!(.(class) title=(title) "data-x"="&");
    assert_eq!(
        html!(cx, p..set {}).render(),
        "<p class=\"a&quot;b\" title=\"&lt;t&gt;\" data-x=\"&amp;\"></p>",
    );
}

#[test]
fn component_is_handed_attributes() {
    let cx = &Scope::new();
    let wide = true;
    let page = html!(cx,
        @cell { "a" }
        @cell[.wide[wide] colspan=2] { "b" }
        @field("x")
        @field[required maxlength=3]("y")
        @bare[.thin]
        @bare()
    );
    assert_eq!(
        page.render(),
        "<td class=\"cell\">a</td><td class=\"cell wide\" colspan=\"2\">b</td>\
         <input class=\"field x\" type=\"text\" name=\"x\">\
         <input class=\"field y\" type=\"text\" name=\"y\" required maxlength=\"3\">\
         <hr class=\"thin\"><hr>",
    );
}

#[test]
fn component_with_statements() {
    let cx = &Scope::new();
    let n = 2;
    let page = html!(cx,
        @shout("a") { "!" }
        @shout[.loud data-n=(n)]("b") { (n) }
        @shout[#s]("c", html!(cx, (n)))
        @either[.x](true)
        @either(false)
    );
    assert_eq!(
        page.render(),
        "<p>A!</p><p class=\"loud\" data-n=\"2\">B2</p><p id=\"s\">C2</p>\
         <h1 class=\"x\">big</h1><h2>small</h2>",
    );
}

#[test]
fn attributes_are_passed_along() {
    let cx = &Scope::new();
    let table = Table { name: "t" };
    let page = html!(cx,
        @outer[.inner title="x"] { "a" }
        @outer { "b" }
        @table.row[.odd] { "c" }
        @table.row { "d" }
    );
    assert_eq!(
        page.render(),
        "<td class=\"cell outer inner\" title=\"x\" data-outer>a</td>\
         <td class=\"cell outer\" data-outer>b</td>\
         <tr class=\"odd\" data-table=\"t\">c</tr><tr data-table=\"t\">d</tr>",
    );
}

#[test]
fn a_spread_is_evaluated_once() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static CALLS: AtomicUsize = AtomicUsize::new(0);
    fn pick<'a>(sets: [Attrs<'a>; 2]) -> Attrs<'a> {
        sets[CALLS.fetch_add(1, Ordering::Relaxed) % 2]
    }

    let cx = &Scope::new();
    let sets = [attrs!(.a title="a"), attrs!(.b title="b")];
    let page = html!(cx, @bare[.x ..(pick(sets))] @bare[..(pick(sets))] hr ..(pick(sets)););
    assert_eq!(
        page.render(),
        "<hr class=\"x a\" title=\"a\"><hr class=\"b\" title=\"b\"><hr class=\"a\" title=\"a\">",
    );
    assert_eq!(CALLS.load(Ordering::Relaxed), 3);

    let set = attrs!(.y ..(pick(sets)));
    assert_eq!(CALLS.load(Ordering::Relaxed), 4);
    let twice = html!(cx, hr ..set; hr ..set;);
    assert_eq!(
        twice.render(),
        "<hr class=\"y b\" title=\"b\"><hr class=\"y b\" title=\"b\">"
    );
    assert_eq!(CALLS.load(Ordering::Relaxed), 4);
}

#[test]
fn nothing_passed_along_is_still_nothing() {
    #[component]
    fn is_none(cx: &Scope, attrs: Attrs) -> Html {
        let none = attrs.__gaud_write.is_none();
        html!(cx, (none))
    }

    #[component]
    fn passes(cx: &Scope, attrs: Attrs) -> Html {
        html!(cx, @is_none[..attrs])
    }

    let cx = &Scope::new();
    assert_eq!(html!(cx, @passes() @passes[.a]).render(), "truefalse");
}

#[test]
fn html_to_takes_a_spread() {
    let set = attrs!(.odd);
    let mut buf = gaud::Buffer::new();
    gaud::html_to!(&mut buf, p.own ..set title="t" { "b" });
    assert_eq!(buf.as_str(), "<p class=\"own odd\" title=\"t\">b</p>");
}

const FIELD: Escaped = escaped!("border px-2");
const TEXT: Attrs<'static> = attrs!(class=<FIELD> type="text");
static WIDE: Attrs<'static> = attrs!(.wide ..TEXT required);

fn shared() -> Attrs<'static> {
    attrs!(.shared data-x="1")
}

#[test]
fn a_set_that_borrows_nothing_is_static() {
    let cx = &Scope::new();
    let name = "n";
    let page = html!(cx, input ..TEXT name=(name); input.own ..WIDE; hr ..(shared()););
    assert_eq!(
        page.render(),
        "<input class=\"border px-2\" type=\"text\" name=\"n\">\
         <input class=\"own wide border px-2\" type=\"text\" required>\
         <hr class=\"shared\" data-x=\"1\">",
    );
}

#[test]
fn called_as_a_function() {
    let cx = &Scope::new();
    let body = html!(cx, "a");
    let wide = true;
    let set = attrs!(.wide[wide]);
    let with = cell(cx, set, &body);
    let without = cell(cx, Attrs::NONE, &body);
    let owned = shout(cx, "b", attrs!(.loud), html!(cx, "!"));
    assert_eq!(with.render(), "<td class=\"cell wide\">a</td>");
    assert_eq!(without.render(), "<td class=\"cell\">a</td>");
    assert_eq!(owned.render(), "<p class=\"loud\">B!</p>");
    assert_eq!(owned.render(), "<p class=\"loud\">B!</p>");
}

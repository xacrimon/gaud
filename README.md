# gaud

Lazy HTML templates for Rust that stay cheap to compile.

`html!` returns an `Html`, which is a pointer to a closure that writes into a buffer when it's rendered. The closure is kept in a `Scope` that's passed along, so making an `Html` never touches the allocator. Every template has the same type, so they can be returned, stored and passed to each other without generics, and nothing is compiled more than once. The crate has no dependencies.

```rust
use gaud::{Html, Scope, component, html};

#[component]
fn panel(cx: &Scope, title: &str, body: Html) -> Html {
    html!(cx,
        section.panel {
            h2 { (title) }
            (body)
        }
    )
}

let names = ["Lyra", "Bon Bon"];
let cx = &Scope::new();
let page = html!(cx,
    @panel("Ponies") {
        ul { @for name in names { li { (name) } } }
    }
);
assert_eq!(
    page.render(),
    "<section class=\"panel\"><h2>Ponies</h2><ul><li>Lyra</li><li>Bon Bon</li></ul></section>",
);
```

The syntax is documented on the `html!` macro, and components on `#[component]`.

The `bench` directory has the same set of pages written with gaud, maud and hypertext, which is what compile time and render speed are compared on.

## License

MIT

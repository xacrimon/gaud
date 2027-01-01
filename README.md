# gaud

[![crates.io](https://img.shields.io/crates/v/gaud.svg)](https://crates.io/crates/gaud)
[![docs.rs](https://img.shields.io/docsrs/gaud)](https://docs.rs/gaud)

Lazy HTML templates for Rust that compile fast with tiny code size.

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

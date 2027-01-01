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

## Benchmarks

The `bench` directory has the 77 pages of a real application, a killboard, written once each with gaud, with maud's `html!` and `html_lazy!`, and with hypertext. They all show the same data and render the same 4.7 MB of HTML in total.

| | render | `cargo check` | debug build | release build | code size |
|---|---|---|---|---|---|
| gaud | 1.37 ms | 0.40 s | 0.67 s | 1.12 s | 179 kB |
| hypertext 0.12.1 | 2.08 ms | 0.62 s | 1.05 s | 1.66 s | 518 kB |
| maud 0.28.0, `html_lazy!` | 3.00 ms | 0.48 s | 0.86 s | 1.89 s | 220 kB |
| maud 0.28.0, `html!` | 4.85 ms | 0.33 s | 0.56 s | 0.92 s | 208 kB |

The three build columns are how long it takes to compile the crate with the templates again after a change, without incremental compilation and with the dependencies already built. Plain maud is still the cheapest to compile, and gaud is the cheapest of the lazy ones.

Code size is what the templates add to the release binary. It's the machine code of the crate they're in and of the library, including what the library has that's compiled again for each template, and it leaves out the data the pages show, the benchmark itself and `std`, which are the same 577 kB for all four.

These were measured on an Apple M4 Pro with Rust 1.100.

## License

MIT

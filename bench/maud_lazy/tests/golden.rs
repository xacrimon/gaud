//! Checks that the pages come out the same as gaud's.

#[test]
fn pages_render_what_gaud_renders() {
    shared::golden::check::<maud_lazy_bench::Handlers>(|html| html);
}

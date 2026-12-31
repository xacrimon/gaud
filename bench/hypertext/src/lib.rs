//! A port of the pages of a killboard, for measuring hypertext on the markup
//! of a real application.
//!
//! The modules follow the application's: `layout` is the document shell,
//! `components` the building blocks, `feed` the activity feed of the entity
//! pages, and `routes` has a module per page. Only the templates are here,
//! and what they show comes from the module of the same name in `shared`.

// `Card viewer=viewer` ends up as a struct literal, and there's no shorthand for it in a template.
#![allow(clippy::redundant_field_names)]

pub mod components;
pub mod feed;
pub mod fmt;
pub mod hypertext_elements;
pub mod layout;
pub mod prelude;
pub mod routes;

use hypertext::Buffer;
use shared::Page;
pub use shared::data;
use shared::run::Library;

/// The application as the benchmark sees it.
pub struct App(shared::App);

impl Library for App {
    fn new(app: shared::App) -> Self {
        App(app)
    }

    fn render(&mut self, page: &Page, mut out: String) -> String {
        out.clear();
        // XSS SAFETY: The string is empty.
        let mut buffer = Buffer::dangerously_from_string(out);
        routes::show(&self.0, page, &mut buffer);
        buffer.rendered().into_inner()
    }
}

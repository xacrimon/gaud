//! The pages of the killboard with maud's `html_lazy!`, where a template is a
//! closure that writes into the output it's given when it's rendered.
//!
//! The records that the templates show come from the module of the same name
//! in `shared`.

pub mod components;
pub mod feed;
pub mod fmt;
pub mod layout;
pub mod routes;

use shared::run::Library;
use shared::{App, Page};

/// The handlers of the pages, for one kind of viewer.
pub struct Handlers(App);

impl Library for Handlers {
    fn new(app: App) -> Self {
        Handlers(app)
    }

    fn render(&mut self, page: &Page, out: String) -> String {
        routes::show(&self.0, page, out).into_string()
    }
}

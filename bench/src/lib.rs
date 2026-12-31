//! A port of the pages of a killboard, for measuring gaud on the markup of a
//! real application.
//!
//! The modules follow the application's: `layout` is the document shell,
//! `components` the building blocks, `feed` the activity feed of the entity
//! pages, and `routes` has a module per page. Only the templates are here,
//! and what they show comes from the module of the same name in `shared`.

pub mod components;
pub mod feed;
pub mod fmt;
pub mod layout;
pub mod routes;

use gaud::{Buffer, Context, Render, Scope};
use shared::Page;
pub use shared::data;
use shared::run::Library;
use std::ops::Deref;

/// What every template is handed, which is the scope and what the
/// application knows about the request and itself.
pub struct App {
    pub scope: Scope,
    app: shared::App,
}

impl Context for App {
    fn scope(&self) -> &Scope {
        &self.scope
    }
}

impl Deref for App {
    type Target = shared::App;

    fn deref(&self) -> &shared::App {
        &self.app
    }
}

impl Library for App {
    fn new(app: shared::App) -> Self {
        App {
            scope: Scope::new(),
            app,
        }
    }

    fn render(&mut self, page: &Page, mut out: String) -> String {
        // Every request has a scope of its own.
        self.scope = Scope::new();
        out.clear();
        let mut buf = Buffer::from_string(out);
        routes::show(self, page).render_to(&mut buf);
        buf.into_string()
    }
}

//! A port of the pages of a killboard, for measuring gaud on the markup of a
//! real application.
//!
//! The modules follow the application's: `layout` is the document shell,
//! `components` the building blocks, `feed` the activity feed of the entity
//! pages, and `routes` has a module per page. `data` makes up what they show.

pub mod components;
pub mod data;
pub mod feed;
pub mod fmt;
pub mod layout;
pub mod routes;

use data::{Role, Universe, Viewer};
use gaud::{Context, Html, Scope};

/// What every template is handed, which is the scope and what the
/// application knows about the request and itself.
pub struct App {
    pub scope: Scope,
    pub viewer: Option<Viewer>,
    /// Whether login is configured.
    pub login: bool,
    pub debug: bool,
    pub version: &'static str,
    pub now: i64,
}

impl Context for App {
    fn scope(&self) -> &Scope {
        &self.scope
    }
}

impl App {
    pub fn new(viewer: Option<Viewer>) -> Self {
        App {
            scope: Scope::new(),
            viewer,
            login: true,
            debug: false,
            version: "0.42.1+3f9c2ab",
            now: data::NOW,
        }
    }

    /// Returns the URL of a built asset, which has a hash of its contents.
    pub fn asset(&self, name: &str) -> &'static str {
        match name {
            "index.css" => "/assets/index.5d1c09ae7b3f.css",
            "site.js" => "/assets/site.a81f4e2290cd.js",
            "wabbit.js" => "/assets/wabbit.07be61c3d5a4.js",
            "live_map.js" => "/assets/live_map.e4402b9f18c7.js",
            "autoreload.js" => "/assets/autoreload.19c8d0a7e6f2.js",
            _ => panic!("no asset named {name}"),
        }
    }
}

/// Who a page is rendered for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Who {
    Anonymous,
    /// Logged in, without access to wabbit.
    Pilot,
    User,
    Admin,
}

impl Who {
    pub const ALL: [Who; 4] = [Who::Anonymous, Who::Pilot, Who::User, Who::Admin];

    pub fn app(self, universe: &Universe) -> App {
        App::new(match self {
            Who::Anonymous => None,
            Who::Pilot => Some(universe.viewer(None)),
            Who::User => Some(universe.viewer(Some(Role::User))),
            Who::Admin => Some(universe.viewer(Some(Role::Admin))),
        })
    }
}

trait View {
    fn build<'a>(&'a self, cx: &'a App) -> Html<'a>;
}

struct Shown<D> {
    data: D,
    view: for<'a> fn(&'a App, &'a D) -> Html<'a>,
}

impl<D> View for Shown<D> {
    fn build<'a>(&'a self, cx: &'a App) -> Html<'a> {
        (self.view)(cx, &self.data)
    }
}

/// A page with the data it shows.
pub struct Page {
    pub name: &'static str,
    /// The route it was ported from.
    pub route: &'static str,
    pub who: Who,
    view: Box<dyn View>,
}

impl Page {
    pub fn new<D: 'static>(
        name: &'static str,
        route: &'static str,
        who: Who,
        data: D,
        view: for<'a> fn(&'a App, &'a D) -> Html<'a>,
    ) -> Self {
        Page {
            name,
            route,
            who,
            view: Box::new(Shown { data, view }),
        }
    }

    /// Builds the page the way a handler would, without rendering it.
    pub fn build<'a>(&'a self, cx: &'a App) -> Html<'a> {
        self.view.build(cx)
    }
}

/// Returns every page, with its data generated.
pub fn pages() -> Vec<Page> {
    let universe = &Universe::new();
    let mut pages = Vec::new();
    routes::add(universe, &mut pages);
    pages
}

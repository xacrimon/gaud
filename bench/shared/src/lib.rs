//! What the benchmarks of the different libraries have in common, which is
//! everything but the templates.
//!
//! The pages are a port of a killboard's. Each library has a crate with the
//! templates for them, and gets the records to show, the strings that have
//! no markup in them and the program that does the timing from here. That
//! leaves a crate whose compile time and size are only about its templates.

pub mod components;
pub mod data;
pub mod feed;
pub mod fmt;
pub mod golden;
pub mod routes;
pub mod run;

use data::{Role, Universe, Viewer};

/// What an application knows about itself and the request, which every
/// template can be handed.
#[derive(Clone)]
pub struct App {
    pub viewer: Option<Viewer>,
    /// Whether login is configured.
    pub login: bool,
    pub debug: bool,
    pub version: &'static str,
    pub now: i64,
}

impl App {
    pub fn new(viewer: Option<Viewer>) -> Self {
        App {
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

/// What a page is about, with a variant for every template that's rendered
/// on its own. A library's crate has a `match` over these for its router.
#[allow(clippy::large_enum_variant)]
pub enum View {
    Home(routes::home::Home),
    HomeFeed(routes::home::Home),
    /// The ID of a killmail that was queued.
    KillmailPosted(u64),
    Kill(routes::kill::shown::Killmail),
    /// Only the attackers that are collapsed on the page.
    KillAttackers(routes::kill::shown::Killmail),
    Character(routes::character::Character),
    CharacterFeed(routes::character::Character),
    Corporation(routes::corporation::Corporation),
    Alliance(routes::alliance::Alliance),
    Faction(routes::faction::Faction),
    Ship(routes::ship::Ship),
    Group(routes::group::Group),
    System(routes::system::System),
    Region(routes::region::Region),
    Search(routes::search::Search),
    Problem(routes::errors::Problem),
    Map(routes::wabbit::frame::Frame),
    MapSystem(routes::wabbit::map_view::OnMap),
    History(routes::wabbit::history_list::History),
    Alerts(routes::wabbit::alert_list::Alerts),
    Rulesets(routes::wabbit::ruleset_list::Rulesets),
    WebhookRefused(routes::wabbit::ruleset_list::Rulesets),
    Ruleset(routes::wabbit::ruleset_view::Shown),
    RulesetChanged(routes::wabbit::ruleset_view::Shown),
    Grids(routes::wabbit::grid_list::Grids),
    GridsLive(routes::wabbit::grid_list::Grids),
    GridsOrdered(routes::wabbit::grid_list::Grids),
    Grid(routes::wabbit::grid_view::Grid),
    GridLive(routes::wabbit::grid_view::Grid),
    ReportFailed(routes::wabbit::grid_view::Failed),
    Locals(routes::wabbit::local_list::Local),
    LocalsLive(routes::wabbit::local_list::Local),
    Local(routes::wabbit::local_view::Local),
    LocalLive(routes::wabbit::local_view::Local),
    Sites(routes::wabbit::site_list::Sites),
    SitesLive(routes::wabbit::site_list::Sites),
    SitesTravel(routes::wabbit::site_list::Refused),
    Clients(routes::wabbit::client_list::Clients),
    ClientRegistered(routes::wabbit::client_list::Clients),
    Proxies(routes::wabbit::proxy_list::Proxies),
    ProxyRefused(routes::wabbit::proxy_list::Proxies),
    ProxyListRefused(routes::wabbit::proxy_list::Proxies),
    Users(routes::wabbit::user_list::Users),
    UserRefused(routes::wabbit::user_list::Users),
}

/// A page with the data it shows.
pub struct Page {
    pub name: &'static str,
    /// The route it was ported from.
    pub route: &'static str,
    pub who: Who,
    pub view: View,
}

impl Page {
    pub fn new<D>(
        name: &'static str,
        route: &'static str,
        who: Who,
        data: D,
        view: fn(D) -> View,
    ) -> Self {
        Page {
            name,
            route,
            who,
            view: view(data),
        }
    }
}

/// Returns every page, with its data generated.
pub fn pages() -> Vec<Page> {
    let universe = &Universe::new();
    let mut pages = Vec::new();
    routes::add(universe, &mut pages);
    pages
}

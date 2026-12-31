//! The handlers, in the module named after the first path segment of their route.

pub mod alliance;
pub mod character;
pub mod corporation;
pub mod errors;
pub mod faction;
pub mod group;
pub mod home;
pub mod kill;
pub mod region;
pub mod search;
pub mod ship;
pub mod system;
pub mod wabbit;

use maud::Html;
use shared::{App, Page, View};

/// Renders a page the way its handler would.
pub fn show(app: &App, page: &Page) -> Html {
    match &page.view {
        View::Home(home) => home::show(app, home),
        View::HomeFeed(home) => crate::feed::latest_section(&home.feed),
        View::KillmailPosted(id) => home::post_killmail(*id),
        View::Kill(killmail) => kill::show(app, killmail),
        View::KillAttackers(killmail) => kill::attackers_only(killmail),
        View::Character(found) => character::show(app, found),
        View::CharacterFeed(found) => character::feed_only(found),
        View::Corporation(found) => corporation::show(app, found),
        View::Alliance(found) => alliance::show(app, found),
        View::Faction(found) => faction::show(app, found),
        View::Ship(found) => ship::show(app, found),
        View::Group(found) => group::show(app, found),
        View::System(found) => system::show(app, found),
        View::Region(found) => region::show(app, found),
        View::Search(search) => search::result_list(search),
        View::Problem(problem) => errors::error_page(app, problem),
        View::Map(frame) => wabbit::map_view::map_page(app, frame),
        View::MapSystem(found) => wabbit::map_view::system_on_map(app, found),
        View::History(found) => wabbit::history_list::history_page(app, found),
        View::Alerts(alerts) => wabbit::alert_list::alerts_page(app, alerts),
        View::Rulesets(data) => wabbit::ruleset_list::show(app, data),
        View::WebhookRefused(data) => wabbit::ruleset_list::webhook_refused(data),
        View::Ruleset(data) => wabbit::ruleset_view::show(app, data),
        View::RulesetChanged(data) => wabbit::ruleset_view::changed(app, data),
        View::Grids(shown) => wabbit::grid_list::show(app, shown),
        View::GridsLive(shown) => wabbit::grid_list::news(shown),
        View::GridsOrdered(shown) => wabbit::grid_list::listed(shown),
        View::Grid(shown) => wabbit::grid_view::show(app, shown),
        View::GridLive(shown) => wabbit::grid_view::news(shown),
        View::ReportFailed(failed) => wabbit::grid_view::report_failed(app, failed),
        View::Locals(shown) => wabbit::local_list::show(app, shown),
        View::LocalsLive(shown) => wabbit::local_list::news(shown),
        View::Local(shown) => wabbit::local_view::show(app, shown),
        View::LocalLive(shown) => wabbit::local_view::news(shown),
        View::Sites(sites) => wabbit::site_list::sites_page(app, sites),
        View::SitesLive(sites) => wabbit::site_list::sites_live(app, sites),
        View::SitesTravel(refused) => wabbit::site_list::travel(refused),
        View::Clients(data) => wabbit::client_list::show(app, data),
        View::ClientRegistered(data) => wabbit::client_list::listed(data),
        View::Proxies(data) => wabbit::proxy_list::show(app, data),
        View::ProxyRefused(data) => wabbit::proxy_list::proxy_refused(data),
        View::ProxyListRefused(data) => wabbit::proxy_list::list_refused(data),
        View::Users(data) => wabbit::user_list::show(app, data),
        View::UserRefused(data) => wabbit::user_list::refused(data),
    }
}

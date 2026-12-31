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

use crate::App;
use gaud::Html;
use shared::{Page, View};

/// Builds a page the way its handler would, without rendering it.
pub fn show<'a>(cx: &'a App, page: &'a Page) -> Html<'a> {
    match &page.view {
        View::Home(home) => home::show(cx, home),
        View::HomeFeed(home) => home::feed_only(cx, home),
        View::KillmailPosted(id) => home::post_killmail(cx, id),
        View::Kill(killmail) => kill::show(cx, killmail),
        View::KillAttackers(killmail) => kill::attackers_only(cx, killmail),
        View::Character(found) => character::show(cx, found),
        View::CharacterFeed(found) => character::feed_only(cx, found),
        View::Corporation(found) => corporation::show(cx, found),
        View::Alliance(found) => alliance::show(cx, found),
        View::Faction(found) => faction::show(cx, found),
        View::Ship(found) => ship::show(cx, found),
        View::Group(found) => group::show(cx, found),
        View::System(found) => system::show(cx, found),
        View::Region(found) => region::show(cx, found),
        View::Search(search) => search::result_list(cx, search),
        View::Problem(problem) => errors::error_page(cx, problem),
        View::Map(frame) => wabbit::map_view::map_page(cx, frame),
        View::MapSystem(found) => wabbit::map_view::system_on_map(cx, found),
        View::History(found) => wabbit::history_list::history_page(cx, found),
        View::Alerts(alerts) => wabbit::alert_list::alerts_page(cx, alerts),
        View::Rulesets(data) => wabbit::ruleset_list::show(cx, data),
        View::WebhookRefused(data) => wabbit::ruleset_list::webhook_refused(cx, data),
        View::Ruleset(data) => wabbit::ruleset_view::show(cx, data),
        View::RulesetChanged(data) => wabbit::ruleset_view::changed(cx, data),
        View::Grids(shown) => wabbit::grid_list::show(cx, shown),
        View::GridsLive(shown) => wabbit::grid_list::news(cx, shown),
        View::GridsOrdered(shown) => wabbit::grid_list::ordered(cx, shown),
        View::Grid(shown) => wabbit::grid_view::show(cx, shown),
        View::GridLive(shown) => wabbit::grid_view::news(cx, shown),
        View::ReportFailed(failed) => wabbit::grid_view::report_failed(cx, failed),
        View::Locals(shown) => wabbit::local_list::show(cx, shown),
        View::LocalsLive(shown) => wabbit::local_list::news(cx, shown),
        View::Local(shown) => wabbit::local_view::show(cx, shown),
        View::LocalLive(shown) => wabbit::local_view::news(cx, shown),
        View::Sites(sites) => wabbit::site_list::sites_page(cx, sites),
        View::SitesLive(sites) => wabbit::site_list::sites_live(cx, sites),
        View::SitesTravel(refused) => wabbit::site_list::travel(cx, refused),
        View::Clients(data) => wabbit::client_list::show(cx, data),
        View::ClientRegistered(data) => wabbit::client_list::registered(cx, data),
        View::Proxies(data) => wabbit::proxy_list::show(cx, data),
        View::ProxyRefused(data) => wabbit::proxy_list::proxy_refused(cx, data),
        View::ProxyListRefused(data) => wabbit::proxy_list::list_refused(cx, data),
        View::Users(data) => wabbit::user_list::show(cx, data),
        View::UserRefused(data) => wabbit::user_list::refused(cx, data),
    }
}

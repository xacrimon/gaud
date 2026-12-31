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

use crate::prelude::*;
use hypertext::Buffer;
use shared::{App, Page, View};

/// Renders a page the way its handler would.
pub fn show(cx: &App, page: &Page, buffer: &mut Buffer) {
    match &page.view {
        View::Home(home) => home::show(cx, home).render_to(buffer),
        View::HomeFeed(home) => home::feed_only(home).render_to(buffer),
        View::KillmailPosted(id) => home::post_killmail(*id).render_to(buffer),
        View::Kill(killmail) => kill::show(cx, killmail).render_to(buffer),
        View::KillAttackers(killmail) => kill::attackers_only(killmail).render_to(buffer),
        View::Character(found) => character::show(cx, found).render_to(buffer),
        View::CharacterFeed(found) => character::feed_only(found).render_to(buffer),
        View::Corporation(found) => corporation::show(cx, found).render_to(buffer),
        View::Alliance(found) => alliance::show(cx, found).render_to(buffer),
        View::Faction(found) => faction::show(cx, found).render_to(buffer),
        View::Ship(found) => ship::show(cx, found).render_to(buffer),
        View::Group(found) => group::show(cx, found).render_to(buffer),
        View::System(found) => system::show(cx, found).render_to(buffer),
        View::Region(found) => region::show(cx, found).render_to(buffer),
        View::Search(search) => search::result_list(search).render_to(buffer),
        View::Problem(problem) => errors::error_page(cx, problem).render_to(buffer),
        View::Map(frame) => wabbit::map_view::map_page(cx, frame).render_to(buffer),
        View::MapSystem(found) => wabbit::map_view::system_on_map(cx, found).render_to(buffer),
        View::History(found) => wabbit::history_list::history_page(cx, found).render_to(buffer),
        View::Alerts(alerts) => wabbit::alert_list::alerts_page(cx, alerts).render_to(buffer),
        View::Rulesets(data) => wabbit::ruleset_list::show(cx, data).render_to(buffer),
        View::WebhookRefused(data) => wabbit::ruleset_list::webhook_refused(data).render_to(buffer),
        View::Ruleset(data) => wabbit::ruleset_view::show(cx, data).render_to(buffer),
        View::RulesetChanged(data) => wabbit::ruleset_view::changed(cx, data).render_to(buffer),
        View::Grids(shown) => wabbit::grid_list::show(cx, shown).render_to(buffer),
        View::GridsLive(shown) => wabbit::grid_list::news(shown).render_to(buffer),
        View::GridsOrdered(shown) => wabbit::grid_list::ordered(shown).render_to(buffer),
        View::Grid(shown) => wabbit::grid_view::show(cx, shown).render_to(buffer),
        View::GridLive(shown) => wabbit::grid_view::news(shown).render_to(buffer),
        View::ReportFailed(failed) => {
            wabbit::grid_view::report_failed(cx, failed).render_to(buffer)
        }
        View::Locals(shown) => wabbit::local_list::show(cx, shown).render_to(buffer),
        View::LocalsLive(shown) => wabbit::local_list::news(shown).render_to(buffer),
        View::Local(shown) => wabbit::local_view::show(cx, shown).render_to(buffer),
        View::LocalLive(shown) => wabbit::local_view::news(shown).render_to(buffer),
        View::Sites(sites) => wabbit::site_list::sites_page(cx, sites).render_to(buffer),
        View::SitesLive(sites) => wabbit::site_list::sites_live(cx, sites).render_to(buffer),
        View::SitesTravel(refused) => wabbit::site_list::travel(refused).render_to(buffer),
        View::Clients(data) => wabbit::client_list::show(cx, data).render_to(buffer),
        View::ClientRegistered(data) => wabbit::client_list::registered(data).render_to(buffer),
        View::Proxies(data) => wabbit::proxy_list::show(cx, data).render_to(buffer),
        View::ProxyRefused(data) => wabbit::proxy_list::proxy_refused(data).render_to(buffer),
        View::ProxyListRefused(data) => wabbit::proxy_list::list_refused(data).render_to(buffer),
        View::Users(data) => wabbit::user_list::show(cx, data).render_to(buffer),
        View::UserRefused(data) => wabbit::user_list::refused(data).render_to(buffer),
    }
}

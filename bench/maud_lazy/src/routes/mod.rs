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

use maud::{Html, ToHtml};
use shared::{App, Page, View};

/// Renders a page the way its handler would, into the storage of `out`.
///
/// Every page has a type of its own, so they can only be brought together once they're rendered.
pub fn show(app: &App, page: &Page, out: String) -> Html {
    match &page.view {
        View::Home(home) => home::show(app, home).to_html_with_buffer(out),
        View::HomeFeed(home) => crate::feed::latest_section(&home.feed).to_html_with_buffer(out),
        View::KillmailPosted(id) => home::post_killmail(*id).to_html_with_buffer(out),
        View::Kill(killmail) => kill::show(app, killmail).to_html_with_buffer(out),
        View::KillAttackers(killmail) => kill::attackers_only(killmail).to_html_with_buffer(out),
        View::Character(found) => character::show(app, found).to_html_with_buffer(out),
        View::CharacterFeed(found) => character::feed_only(found).to_html_with_buffer(out),
        View::Corporation(found) => corporation::show(app, found).to_html_with_buffer(out),
        View::Alliance(found) => alliance::show(app, found).to_html_with_buffer(out),
        View::Faction(found) => faction::show(app, found).to_html_with_buffer(out),
        View::Ship(found) => ship::show(app, found).to_html_with_buffer(out),
        View::Group(found) => group::show(app, found).to_html_with_buffer(out),
        View::System(found) => system::show(app, found).to_html_with_buffer(out),
        View::Region(found) => region::show(app, found).to_html_with_buffer(out),
        View::Search(search) => search::result_list(search).to_html_with_buffer(out),
        View::Problem(problem) => errors::error_page(app, problem).to_html_with_buffer(out),
        View::Map(frame) => wabbit::map_view::map_page(app, frame).to_html_with_buffer(out),
        View::MapSystem(found) => {
            wabbit::map_view::system_on_map(app, found).to_html_with_buffer(out)
        }
        View::History(found) => {
            wabbit::history_list::history_page(app, found).to_html_with_buffer(out)
        }
        View::Alerts(alerts) => {
            wabbit::alert_list::alerts_page(app, alerts).to_html_with_buffer(out)
        }
        View::Rulesets(data) => wabbit::ruleset_list::show(app, data).to_html_with_buffer(out),
        View::WebhookRefused(data) => {
            wabbit::ruleset_list::webhook_refused(data).to_html_with_buffer(out)
        }
        View::Ruleset(data) => wabbit::ruleset_view::show(app, data).to_html_with_buffer(out),
        View::RulesetChanged(data) => {
            wabbit::ruleset_view::changed(app, data).to_html_with_buffer(out)
        }
        View::Grids(shown) => wabbit::grid_list::show(app, shown).to_html_with_buffer(out),
        View::GridsLive(shown) => wabbit::grid_list::news(shown).to_html_with_buffer(out),
        View::GridsOrdered(shown) => wabbit::grid_list::listed(shown).to_html_with_buffer(out),
        View::Grid(shown) => wabbit::grid_view::show(app, shown).to_html_with_buffer(out),
        View::GridLive(shown) => wabbit::grid_view::news(shown).to_html_with_buffer(out),
        View::ReportFailed(failed) => {
            wabbit::grid_view::report_failed(app, failed).to_html_with_buffer(out)
        }
        View::Locals(shown) => wabbit::local_list::show(app, shown).to_html_with_buffer(out),
        View::LocalsLive(shown) => wabbit::local_list::news(shown).to_html_with_buffer(out),
        View::Local(shown) => wabbit::local_view::show(app, shown).to_html_with_buffer(out),
        View::LocalLive(shown) => wabbit::local_view::news(shown).to_html_with_buffer(out),
        View::Sites(sites) => wabbit::site_list::sites_page(app, sites).to_html_with_buffer(out),
        View::SitesLive(sites) => {
            wabbit::site_list::sites_live(app, sites).to_html_with_buffer(out)
        }
        View::SitesTravel(refused) => wabbit::site_list::travel(refused).to_html_with_buffer(out),
        View::Clients(data) => wabbit::client_list::show(app, data).to_html_with_buffer(out),
        View::ClientRegistered(data) => wabbit::client_list::listed(data).to_html_with_buffer(out),
        View::Proxies(data) => wabbit::proxy_list::show(app, data).to_html_with_buffer(out),
        View::ProxyRefused(data) => {
            wabbit::proxy_list::proxy_refused(data).to_html_with_buffer(out)
        }
        View::ProxyListRefused(data) => {
            wabbit::proxy_list::list_refused(data).to_html_with_buffer(out)
        }
        View::Users(data) => wabbit::user_list::show(app, data).to_html_with_buffer(out),
        View::UserRefused(data) => wabbit::user_list::refused(data).to_html_with_buffer(out),
    }
}

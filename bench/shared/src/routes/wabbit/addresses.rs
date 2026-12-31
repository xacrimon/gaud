//! The URLs of the wabbit pages.

use super::paging;

pub const MAP: &str = "/wabbit/map";
pub const HISTORY: &str = "/wabbit/history";
pub const ALERTS: &str = "/wabbit/alerts";
pub const RULESETS: &str = "/wabbit/rulesets";
pub const WEBHOOKS: &str = "/wabbit/webhooks";
pub const GRIDS: &str = "/wabbit/grids";
pub const LOCAL: &str = "/wabbit/local";
pub const SITES: &str = "/wabbit/sites";
pub const CLIENTS: &str = "/wabbit/clients";
pub const PROXIES: &str = "/wabbit/proxies";
pub const PROXY_LISTS: &str = "/wabbit/proxies/lists";
pub const USERS: &str = "/wabbit/users";

pub fn on_map(system_id: u64) -> String {
    format!("{MAP}#{system_id}")
}

pub fn history_of(system_id: u64) -> String {
    paging::link(HISTORY, &[("places", &format!("#{system_id}"))])
}

pub fn grid(structure_id: u64) -> String {
    format!("{GRIDS}/{structure_id}")
}

pub fn local(system_id: u64) -> String {
    format!("{LOCAL}/{system_id}")
}

pub fn ruleset(id: u64) -> String {
    format!("{RULESETS}/{id}")
}

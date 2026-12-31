//! The wabbit section, a restricted part of the site with one module per page.
//!
//! `frame` has the parts that surround every page and `addresses` has the URLs. Short lists
//! and forms are built with `listing`, and long lists are paged with `paging`. `filters` has
//! the filter that rules and history pages share, and `filter_fields` its form fields.

pub mod addresses;
pub mod alert_list;
pub mod client_list;
pub mod count_fields;
pub mod desktop;
pub mod filter_fields;
pub mod filters;
pub mod frame;
pub mod grid_list;
pub mod grid_view;
pub mod history_list;
pub mod listing;
pub mod local_list;
pub mod local_view;
pub mod map_view;
pub mod marks;
pub mod paging;
pub mod pilot_graph;
pub mod proxy_list;
pub mod reports;
pub mod ruleset_list;
pub mod ruleset_view;
pub mod site_list;
pub mod user_list;
pub mod visit_view;

use crate::Page;
use crate::data::Universe;

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    map_view::add(universe, pages);
    history_list::add(universe, pages);
    alert_list::add(universe, pages);
    ruleset_list::add(universe, pages);
    ruleset_view::add(universe, pages);
    grid_list::add(universe, pages);
    grid_view::add(universe, pages);
    local_list::add(universe, pages);
    local_view::add(universe, pages);
    site_list::add(universe, pages);
    client_list::add(universe, pages);
    proxy_list::add(universe, pages);
    user_list::add(universe, pages);
}

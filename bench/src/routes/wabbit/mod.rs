//! The wabbit section, a restricted part of the site with one module per page.
//!
//! `frame` has the parts that surround every page and `addresses` has the URLs. Short lists
//! and forms are built with `listing`, and long lists are paged with `paging`. `filters` has
//! the filter that rules and history pages share, and `filter_fields` its form fields.

pub mod alert_list;
pub mod client_list;
pub mod count_fields;
pub mod desktop;
pub mod filter_fields;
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

pub use shared::routes::wabbit::{addresses, filters};

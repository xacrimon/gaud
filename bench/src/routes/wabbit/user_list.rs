//! The admin page for the users of wabbit.

use super::frame;
use super::{addresses, listing};
use crate::data::Role;
use crate::{App, components, fmt};
use gaud::{Html, component, html, text};
pub use shared::routes::wabbit::user_list::*;

pub fn show<'a>(cx: &'a App, data: &'a Users) -> Html<'a> {
    html!(cx, @frame::page(&data.frame) { @render(&data.added) })
}

pub fn refused<'a>(cx: &'a App, data: &'a Users) -> Html<'a> {
    html!(cx, @listed(&data.added, data.problem.as_deref()))
}

#[component]
fn render(cx: &App, added: &[User]) -> Html {
    html!(cx,
        @components::section_head("users") {
            @components::note { "characters with access to wabbit" }
        }
        @listing::add_form(&listing::AddForm {
            post: addresses::USERS,
            target: "wabbit-users",
            name: "name",
            title: "character",
            placeholder: "full name",
            max_length: MAX_NAME,
            submit: "add",
            on_failure: "Could not add that character.",
            problems: &[422, 502],
        })
        @listed(added, None)
    )
}

/// Renders the users. `problem` is the reason one couldn't be added.
#[component]
fn listed(cx: &App, added: &[User], problem: Option<&str>) -> Html {
    html!(cx,
        div id="wabbit-users" {
            @listing::problem(problem)
            @listing::table_of(&["name", "role", "added", ""]) {
                @for user in added { @row(user) }
            }
        }
    )
}

#[component]
fn row(cx: &App, user: &User) -> Html {
    let role = match user.role {
        Role::User => "user",
        Role::Admin => "admin",
    };

    html!(cx,
        @listing::row {
            @listing::name { (user.name) }
            @listing::cell { (role) }
            @listing::cell {
                (fmt::timestamp(user.added_at))
                @if let Some(added_by) = &user.added_by { " by " (added_by) }
            }
            @if user.role != Role::Admin {
                @listing::last {
                    @listing::action(
                        "remove",
                        text!((addresses::USERS) "/" (user.character_id) "/remove"),
                        "wabbit-users",
                        Some(text!("Remove " (user.name) " from wabbit?")),
                    )
                }
            }
        }
    )
}

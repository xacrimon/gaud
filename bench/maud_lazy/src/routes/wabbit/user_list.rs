//! The admin page for the users of wabbit.

use super::{addresses, frame, listing};
use crate::components;
use crate::fmt::Timestamp;
use maud::{ToHtml, html_lazy};
use shared::App;
use shared::data::Role;
pub use shared::routes::wabbit::user_list::*;

pub fn show(app: &App, data: &Users) -> impl ToHtml {
    frame::page(
        app,
        &data.frame,
        html_lazy! {
            (components::section_head(
                "users",
                components::note("characters with access to wabbit"),
            ))
            (listing::add_form(&listing::AddForm {
                post: addresses::USERS,
                target: "wabbit-users",
                name: "name",
                title: "character",
                placeholder: "full name",
                max_length: MAX_NAME,
                submit: "add",
                on_failure: "Could not add that character.",
                problems: &[422, 502],
            }))
            (listed(&data.added, None))
        },
    )
}

pub fn refused(data: &Users) -> impl ToHtml {
    listed(&data.added, data.problem.as_deref())
}

/// Renders the users. `problem` is the reason one couldn't be added.
fn listed(added: &[User], problem: Option<&str>) -> impl ToHtml {
    html_lazy! {
        div id="wabbit-users" {
            (listing::problem(problem))
            (listing::table_of(&["name", "role", "added", ""], html_lazy! {
                @for user in added { (row(user)) }
            }))
        }
    }
}

fn row(user: &User) -> impl ToHtml {
    let role = match user.role {
        Role::User => "user",
        Role::Admin => "admin",
    };

    listing::row(html_lazy! {
        (listing::name(&user.name))
        (listing::cell(role))
        (listing::cell(html_lazy! {
            (Timestamp(user.added_at))
            @if let Some(added_by) = &user.added_by { " by " (added_by) }
        }))
        @if user.role != Role::Admin {
            (listing::last(listing::action(
                "remove",
                format_args!("{}/{}/remove", addresses::USERS, user.character_id),
                "wabbit-users",
                Some(format_args!("Remove {} from wabbit?", user.name)),
            )))
        }
    })
}

//! The admin page for the users of wabbit.

use super::addresses;
use super::frame::Framed;
use super::listing::{Action, AddForm, Cell, Last, Name, Problem, Row, Table};
use crate::components::{Note, SectionHead};
use crate::data::Role;
use crate::fmt;
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::user_list::*;

pub fn show(cx: &App, data: &Users) -> impl Renderable {
    maud! {
        Framed cx=cx frame=(&data.frame) {
            SectionHead heading="users" {
                Note { "characters with access to wabbit" }
            }
            AddForm post=(addresses::USERS)
                target="wabbit-users"
                name="name"
                title="character"
                placeholder="full name"
                max_length=MAX_NAME
                submit="add"
                on_failure="Could not add that character."
                problems=(&[422, 502]);
            UserList added=(&data.added) problem=(None);
        }
    }
}

pub fn refused(data: &Users) -> impl Renderable {
    maud! { UserList added=(&data.added) problem=(data.problem.as_deref()); }
}

/// Renders the users. `problem` is the reason one couldn't be added.
#[component]
fn user_list<'a>(added: &'a [User], problem: Option<&'a str>) -> impl Renderable {
    maud! {
        div id="wabbit-users" {
            Problem why=problem;
            Table headings=(&["name", "role", "added", ""]) {
                @for user in added { UserRow user=user; }
            }
        }
    }
}

#[component]
fn user_row<'a>(user: &'a User) -> impl Renderable {
    maud! {
        Row {
            Name { (user.name) }
            Cell { @if user.role == Role::Admin { "admin" } @else { "user" } }
            Cell {
                (fmt::timestamp(user.added_at))
                @if let Some(added_by) = &user.added_by { " by " (added_by) }
            }
            @if user.role != Role::Admin {
                Last {
                    Action name="remove"
                        post=(attribute! { (addresses::USERS) "/" (user.character_id) "/remove" })
                        target="wabbit-users"
                        confirm=(Some(attribute! { "Remove " (user.name) " from wabbit?" }));
                }
            }
        }
    }
}

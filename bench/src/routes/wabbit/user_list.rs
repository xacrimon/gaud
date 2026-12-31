//! The admin page for the users of wabbit.

use super::frame::{self, Frame};
use super::{addresses, listing};
use crate::data::{NOW, Rng, Role, Universe};
use crate::{App, Page, Who, components, fmt};
use gaud::{Html, component, html, text};

// ESI doesn't look up names longer than this.
const MAX_NAME: u32 = 100;

struct User {
    character_id: u64,
    name: String,
    role: Role,
    added_at: i64,
    /// The name of the admin who added them. `None` for the first admin.
    added_by: Option<String>,
}

pub struct Users {
    frame: Frame,
    added: Vec<User>,
    /// The reason a character couldn't be added.
    problem: Option<String>,
}

fn show<'a>(cx: &'a App, data: &'a Users) -> Html<'a> {
    html!(cx, @frame::page(&data.frame) { @render(&data.added) })
}

fn refused<'a>(cx: &'a App, data: &'a Users) -> Html<'a> {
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
                        text!(<addresses::USERS> "/" (user.character_id) "/remove"),
                        "wabbit-users",
                        Some(text!("Remove " (user.name) " from wabbit?")),
                    )
                }
            }
        }
    )
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let users = |seed, problem: Option<String>| {
        let rng = &mut Rng::new(seed);
        let admins: Vec<&str> = (0..3)
            .map(|at| universe.pilots[41 + at * 17].character.name.as_str())
            .collect();
        let mut added: Vec<User> = (0..46)
            .map(|at| {
                let pilot = &universe.pilots[(at * 7 + 41) % universe.pilots.len()];
                User {
                    character_id: pilot.character.id,
                    name: pilot.character.name.clone(),
                    role: if at % 17 == 0 {
                        Role::Admin
                    } else {
                        Role::User
                    },
                    added_at: NOW - rng.range(3_600, 400 * 86_400) as i64,
                    added_by: (at != 0).then(|| (*rng.pick(&admins)).to_owned()),
                }
            })
            .collect();
        added.sort_by(|a, b| a.name.cmp(&b.name));
        Users {
            frame: Frame::new("Users", addresses::USERS),
            added,
            problem,
        }
    };

    pages.push(Page::new(
        "wabbit_users",
        "/wabbit/users",
        Who::Admin,
        users(290, None),
        show,
    ));
    let problem = format!(
        "{} has already been added.",
        universe.pilots[48].character.name
    );
    pages.push(Page::new(
        "wabbit_users_already_added",
        "POST /wabbit/users",
        Who::Admin,
        users(291, Some(problem)),
        refused,
    ));
}

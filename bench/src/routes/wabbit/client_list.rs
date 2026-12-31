//! The page with skynet clients and their characters.

use super::frame;
use super::{addresses, listing};
use crate::{App, components, fmt};
use gaud::{Html, component, html, text};
pub use shared::routes::wabbit::client_list::*;

pub fn show<'a>(cx: &'a App, data: &'a Clients) -> Html<'a> {
    html!(cx, @frame::page(&data.frame) { @render(data) })
}

pub fn registered<'a>(cx: &'a App, data: &'a Clients) -> Html<'a> {
    html!(cx, @listed(data))
}

#[component]
fn render(cx: &App, data: &Clients) -> Html {
    html!(cx,
        @components::section_head("skynet clients") {
            @components::note { "each connects with its own token" }
        }
        @listing::add_form(&listing::AddForm {
            post: addresses::CLIENTS,
            target: "skynet-clients",
            name: "name",
            title: "name",
            placeholder: "where it runs or who runs it",
            max_length: MAX_NAME,
            submit: "register",
            on_failure: "Could not register that client.",
            problems: &[],
        })
        @listed(data)
    )
}

/// Renders the clients and their characters.
#[component]
fn listed(cx: &App, data: &Clients) -> Html {
    html!(cx,
        div id="skynet-clients" {
            @if let Some((name, token)) = &data.new {
                @token_once(name, token)
            }
            @if data.registered.is_empty() {
                @components::empty("No clients yet.")
            } @else {
                @listing::table_of(&["name", "registered", "last seen", ""]) {
                    @for client in &data.registered { @row(client) }
                }
            }
            @components::section_head("characters") {
                @components::note {
                    "of connected clients. characters on the same node see the same interference"
                }
            }
            @if data.characters.is_empty() {
                @components::empty("No clients are connected.")
            } @else {
                @listing::table_of(&["name", "client", "node", "in EVE"]) {
                    @for character in &data.characters { @character_row(character) }
                }
            }
        }
    )
}

#[component]
fn character_row(cx: &App, character: &Character) -> Html {
    let since = fmt::timestamp(character.since);
    let state = html!(cx,
        @if let Some(problem) = &character.problem {
            span class="text-loss" { "offline" }
            " since " (since) ": " (problem)
        } @else {
            span class="text-kill" { "online" }
            " since " (since)
        }
    );

    html!(cx,
        @listing::row {
            @listing::name { (character.name) }
            @listing::cell { (character.client) }
            @listing::cell {
                (character.node)
                @if character.shared { span class="text-loss" { " shared" } }
            }
            @listing::cell { (state) }
        }
    )
}

/// Renders the token of a new client, which is only shown this once.
#[component]
fn token_once(cx: &App, name: &str, token: &str) -> Html {
    html!(cx,
        div class="border-b border-line bg-kill-surface px-4 py-3 font-mono text-xs" {
            p class="text-ink" {
                "The token for " span class="text-ink-strong" { (name) } ". It won't be shown again."
            }
            code class="mt-1.5 block select-all text-[13px] text-kill" { "SKYNET_TOKEN=" (token) }
        }
    )
}

#[component]
fn row(cx: &App, client: &Client) -> Html {
    html!(cx,
        @listing::row {
            @listing::name { (client.name) }
            @listing::cell { (fmt::timestamp(client.registered_at)) " by " (client.registered_by) }
            @listing::cell {
                @if client.connected {
                    span class="text-kill" { "connected" }
                } @else if let Some(seen) = client.last_seen_at {
                    (fmt::timestamp(seen))
                } @else {
                    "never"
                }
            }
            @listing::last {
                @listing::action(
                    "revoke",
                    text!(<addresses::CLIENTS> "/" (client.id) "/revoke"),
                    "skynet-clients",
                    Some(text!("Revoke " (client.name) "? Its token will stop working.")),
                )
            }
        }
    )
}

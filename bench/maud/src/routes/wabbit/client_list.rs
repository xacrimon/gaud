//! The page with skynet clients and their characters.

use super::{addresses, frame, listing};
use crate::components;
use crate::fmt::Timestamp;
use maud::{Html, html};
use shared::App;
pub use shared::routes::wabbit::client_list::*;

pub fn show(app: &App, data: &Clients) -> Html {
    let note = html! { "each connects with its own token" };

    frame::page(
        app,
        &data.frame,
        html! {
            (components::section_head("skynet clients", Some(note), None))
            (listing::add_form(&listing::AddForm {
                post: addresses::CLIENTS,
                target: "skynet-clients",
                name: "name",
                title: "name",
                placeholder: "where it runs or who runs it",
                max_length: MAX_NAME,
                submit: "register",
                on_failure: "Could not register that client.",
                problems: &[],
            }))
            (listed(data))
        },
    )
}

/// Renders the clients and their characters, which is also the answer to a new client.
pub fn listed(data: &Clients) -> Html {
    let note = html! {
        "of connected clients. characters on the same node see the same interference"
    };

    html! {
        div id="skynet-clients" {
            @if let Some((name, token)) = &data.new {
                (token_once(name, token))
            }
            @if data.registered.is_empty() {
                (components::empty("No clients yet."))
            } @else {
                (listing::table_of(&["name", "registered", "last seen", ""], html! {
                    @for client in &data.registered { (row(client)) }
                }))
            }
            (components::section_head("characters", Some(note), None))
            @if data.characters.is_empty() {
                (components::empty("No clients are connected."))
            } @else {
                (listing::table_of(&["name", "client", "node", "in EVE"], html! {
                    @for character in &data.characters { (character_row(character)) }
                }))
            }
        }
    }
}

fn character_row(character: &Character) -> Html {
    listing::row(html! {
        (listing::name(&character.name))
        (listing::cell(character.client.as_deref().unwrap_or_default()))
        (listing::cell(html! {
            @if let Some(node) = character.node { (node) }
            @if character.shared { span class="text-loss" { " shared" } }
        }))
        (listing::cell(html! {
            @if character.problem.is_some() {
                span class="text-loss" { "offline" }
            } @else {
                span class="text-kill" { "online" }
            }
            " since " (Timestamp(character.since))
            @if let Some(problem) = &character.problem { ": " (problem) }
        }))
    })
}

/// Renders the token of a new client, which is only shown this once.
fn token_once(name: &str, token: &str) -> Html {
    html! {
        div class="border-b border-line bg-kill-surface px-4 py-3 font-mono text-xs" {
            p class="text-ink" {
                "The token for " span class="text-ink-strong" { (name) } ". It won't be shown again."
            }
            code class="mt-1.5 block select-all text-[13px] text-kill" { "SKYNET_TOKEN=" (token) }
        }
    }
}

fn row(client: &Client) -> Html {
    listing::row(html! {
        (listing::name(&client.name))
        (listing::cell(html! {
            (Timestamp(client.registered_at)) " by " (client.registered_by)
        }))
        (listing::cell(html! {
            @if client.connected {
                span class="text-kill" { "connected" }
            } @else if let Some(seen) = client.last_seen_at {
                (Timestamp(seen))
            } @else {
                "never"
            }
        }))
        (listing::last(listing::action(
            "revoke",
            format_args!("{}/{}/revoke", addresses::CLIENTS, client.id),
            "skynet-clients",
            Some(format_args!("Revoke {}? Its token will stop working.", client.name)),
        )))
    })
}

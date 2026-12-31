//! The page with skynet clients and their characters.

use super::addresses;
use super::frame::Framed;
use super::listing::{Action, AddForm, Cell, Last, Name, Row, Table};
use crate::components::{Empty, Note, SectionHead};
use crate::fmt;
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::client_list::*;

pub fn show(cx: &App, data: &Clients) -> impl Renderable {
    maud! {
        Framed cx=cx frame=(&data.frame) {
            SectionHead heading="skynet clients" {
                Note { "each connects with its own token" }
            }
            AddForm post=(addresses::CLIENTS)
                target="skynet-clients"
                name="name"
                title="name"
                placeholder="where it runs or who runs it"
                max_length=MAX_NAME
                submit="register"
                on_failure="Could not register that client."
                problems=(&[]);
            ClientList data=data;
        }
    }
}

pub fn registered(data: &Clients) -> impl Renderable {
    maud! { ClientList data=data; }
}

/// Renders the clients and their characters.
#[component]
fn client_list<'a>(data: &'a Clients) -> impl Renderable {
    maud! {
        div id="skynet-clients" {
            @if let Some((name, token)) = &data.new {
                TokenOnce name=name token=token;
            }
            @if data.registered.is_empty() {
                Empty message="No clients yet.";
            } @else {
                Table headings=(&["name", "registered", "last seen", ""]) {
                    @for client in &data.registered { ClientRow client=client; }
                }
            }
            SectionHead heading="characters" {
                Note {
                    "of connected clients. characters on the same node see the same interference"
                }
            }
            @if data.characters.is_empty() {
                Empty message="No clients are connected.";
            } @else {
                Table headings=(&["name", "client", "node", "in EVE"]) {
                    @for character in &data.characters { CharacterRow character=character; }
                }
            }
        }
    }
}

#[component]
fn character_row<'a>(character: &'a Character) -> impl Renderable {
    maud! {
        Row {
            Name { (character.name) }
            Cell { (character.client) }
            Cell {
                (character.node)
                @if character.shared { span class="text-loss" { " shared" } }
            }
            Cell {
                @if character.problem.is_some() {
                    span class="text-loss" { "offline" }
                } @else {
                    span class="text-kill" { "online" }
                }
                " since " (fmt::timestamp(character.since))
                @if let Some(problem) = &character.problem { ": " (problem) }
            }
        }
    }
}

/// Renders the token of a new client, which is only shown this once.
#[component]
fn token_once<'a>(name: &'a str, token: &'a str) -> impl Renderable {
    maud! {
        div class="border-b border-line bg-kill-surface px-4 py-3 font-mono text-xs" {
            p class="text-ink" {
                "The token for " span class="text-ink-strong" { (name) } ". It won't be shown again."
            }
            code class="mt-1.5 block select-all text-[13px] text-kill" { "SKYNET_TOKEN=" (token) }
        }
    }
}

#[component]
fn client_row<'a>(client: &'a Client) -> impl Renderable {
    maud! {
        Row {
            Name { (client.name) }
            Cell { (fmt::timestamp(client.registered_at)) " by " (client.registered_by) }
            Cell {
                @if client.connected {
                    span class="text-kill" { "connected" }
                } @else if let Some(seen) = client.last_seen_at {
                    (fmt::timestamp(seen))
                } @else {
                    "never"
                }
            }
            Last {
                Action name="revoke"
                    post=(attribute! { (addresses::CLIENTS) "/" (client.id) "/revoke" })
                    target="skynet-clients"
                    confirm=(Some(attribute! { "Revoke " (client.name) "? Its token will stop working." }));
            }
        }
    }
}

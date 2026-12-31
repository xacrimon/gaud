//! The page with skynet clients and their characters.

use super::frame::{self, Frame};
use super::{addresses, listing};
use crate::data::{NOW, Rng, Universe};
use crate::{App, Page, Who, components, fmt};
use gaud::{Html, component, html};

const MAX_NAME: u32 = 64;

struct Client {
    id: u64,
    name: String,
    /// A character name.
    registered_by: String,
    registered_at: i64,
    /// When it last connected or disconnected. `None` if it never connected.
    last_seen_at: Option<i64>,
    connected: bool,
}

/// A character of a connected client.
struct Character {
    name: String,
    /// The name of its client. `None` if the client was revoked since.
    client: Option<String>,
    /// The node of the cluster it is on, once it is known.
    node: Option<u64>,
    /// Whether another character is on the same node.
    shared: bool,
    since: i64,
    /// Why it is offline.
    problem: Option<String>,
}

pub struct Clients {
    frame: Frame,
    registered: Vec<Client>,
    characters: Vec<Character>,
    /// The name and token of a client that was just registered.
    new: Option<(String, String)>,
}

fn show<'a>(cx: &'a App, data: &'a Clients) -> Html<'a> {
    html!(cx, @frame::page(&data.frame) { @render(data) })
}

fn registered<'a>(cx: &'a App, data: &'a Clients) -> Html<'a> {
    html!(cx, @listed(data))
}

#[component]
fn render(cx: &App, data: &Clients) -> Html {
    html!(cx,
        @components::section_head("skynet clients", Some("each connects with its own token"), None)
        @listing::add_form(&listing::AddForm {
            post: addresses::CLIENTS,
            target: "#skynet-clients",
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
            @components::section_head(
                "characters",
                Some("of connected clients. characters on the same node see the same interference"),
                None,
            )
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
        @listing::row(
            &html!(cx, (character.name)),
            &[
                html!(cx, (character.client)),
                html!(cx,
                    (character.node)
                    @if character.shared { span class="text-loss" { " shared" } }
                ),
                state.by_ref(),
            ],
            None,
        )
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
        @listing::row(
            &html!(cx, (client.name)),
            &[
                html!(cx, (fmt::timestamp(client.registered_at)) " by " (client.registered_by)),
                html!(cx,
                    @if client.connected {
                        span class="text-kill" { "connected" }
                    } @else if let Some(seen) = client.last_seen_at {
                        (fmt::timestamp(seen))
                    } @else {
                        "never"
                    }
                ),
            ],
            Some(&html!(cx,
                @listing::action(
                    "revoke",
                    &format!("{}/{}/revoke", addresses::CLIENTS, client.id),
                    "#skynet-clients",
                    Some(&format!("Revoke {}? Its token will stop working.", client.name)),
                )
            )),
        )
    )
}

const NAMES: [&str; 9] = [
    "hetzner fsn1",
    "ovh gravelines",
    "basement nuc",
    "Tom's laptop",
    "office <spare> box",
    "vps & friends",
    "staging",
    "home lab 2",
    "oracle free tier",
];
const PROBLEMS: [&str; 4] = [
    "the client was closed",
    "disconnected by the server",
    "the login expired, log in again in the launcher",
    "kicked: \"another client logged in\"",
];

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let clients = |seed, count: usize, online: usize| {
        let rng = &mut Rng::new(seed);
        let registered: Vec<Client> = NAMES[..count]
            .iter()
            .enumerate()
            .map(|(at, name)| {
                let registered_at = NOW - rng.range(86_400, 300 * 86_400) as i64;
                Client {
                    id: 3 + at as u64 * 2,
                    name: (*name).to_owned(),
                    registered_by: universe.pilots[41 + at % 3 * 9].character.name.clone(),
                    registered_at,
                    last_seen_at: (at % 4 != 3).then(|| NOW - rng.range(60, 80_000) as i64),
                    connected: at < online,
                }
            })
            .collect();
        let mut characters: Vec<Character> = Vec::new();
        for (at, client) in registered[..online].iter().enumerate() {
            for _ in 0..rng.range(3, 9) {
                let node = (!rng.chance(8)).then(|| rng.range(1, 30) * 3 + 1000);
                characters.push(Character {
                    name: universe.pilot(rng).character.name.clone(),
                    client: (at != 4).then(|| client.name.clone()),
                    node,
                    shared: false,
                    since: NOW - rng.range(30, 40_000) as i64,
                    problem: rng.chance(15).then(|| (*rng.pick(&PROBLEMS)).to_owned()),
                });
            }
        }
        let nodes: Vec<Option<u64>> = characters.iter().map(|character| character.node).collect();
        for character in &mut characters {
            character.shared = character.node.is_some()
                && nodes.iter().filter(|node| **node == character.node).count() > 1;
        }
        Clients {
            frame: Frame::new("Skynet clients", addresses::CLIENTS),
            registered,
            characters,
            new: None,
        }
    };

    let route = "/wabbit/clients";
    pages.push(Page::new(
        "wabbit_clients",
        route,
        Who::User,
        clients(280, 9, 6),
        show,
    ));
    pages.push(Page::new(
        "wabbit_clients_none",
        route,
        Who::User,
        clients(281, 0, 0),
        show,
    ));
    let mut new = clients(282, 5, 3);
    let name = "jita & perimeter".to_owned();
    new.registered.push(Client {
        id: 31,
        name: name.clone(),
        registered_by: universe.pilots[41].character.name.clone(),
        registered_at: NOW,
        last_seen_at: None,
        connected: false,
    });
    new.new = Some((name, "fake_Zm9vYmFyYmF6cXV4MTIzNA".to_owned()));
    pages.push(Page::new(
        "wabbit_clients_registered",
        "POST /wabbit/clients",
        Who::User,
        new,
        registered,
    ));
}

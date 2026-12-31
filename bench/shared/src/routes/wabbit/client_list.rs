use super::addresses;
use super::frame::Frame;
use crate::data::{NOW, Rng, Universe};
use crate::{Page, View, Who};

pub const MAX_NAME: u32 = 64;

pub struct Client {
    pub id: u64,
    pub name: String,
    /// A character name.
    pub registered_by: String,
    pub registered_at: i64,
    /// When it last connected or disconnected. `None` if it never connected.
    pub last_seen_at: Option<i64>,
    pub connected: bool,
}

/// A character of a connected client.
pub struct Character {
    pub name: String,
    /// The name of its client. `None` if the client was revoked since.
    pub client: Option<String>,
    /// The node of the cluster it is on, once it is known.
    pub node: Option<u64>,
    /// Whether another character is on the same node.
    pub shared: bool,
    pub since: i64,
    /// Why it is offline.
    pub problem: Option<String>,
}

pub struct Clients {
    pub frame: Frame,
    pub registered: Vec<Client>,
    pub characters: Vec<Character>,
    /// The name and token of a client that was just registered.
    pub new: Option<(String, String)>,
}

pub const NAMES: [&str; 9] = [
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
pub const PROBLEMS: [&str; 4] = [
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
        View::Clients,
    ));
    pages.push(Page::new(
        "wabbit_clients_none",
        route,
        Who::User,
        clients(281, 0, 0),
        View::Clients,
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
        View::ClientRegistered,
    ));
}

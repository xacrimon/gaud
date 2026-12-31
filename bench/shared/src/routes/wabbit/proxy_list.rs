use super::addresses;
use super::frame::Frame;
use crate::data::{NOW, Rng, Universe};
use crate::{Page, View, Who};

pub const MAX_PROXY: u32 = 500;
pub const MAX_URL: u32 = 2000;

/// A proxy added by an admin.
pub struct Added {
    pub id: u64,
    /// The proxy without its password.
    pub shown: String,
    /// The name of the admin's character.
    pub added_by: String,
    pub added_at: i64,
}

pub struct ProxyList {
    pub id: u64,
    pub url: String,
    pub added_by: String,
    pub added_at: i64,
    /// The number of proxies at the last successful fetch.
    pub size: u64,
    /// `None` until the first successful fetch.
    pub fetched_at: Option<i64>,
    /// Why the last fetch failed.
    pub error: Option<String>,
}

pub struct Proxies {
    pub frame: Frame,
    pub added: Vec<Added>,
    pub lists: Vec<ProxyList>,
    /// The reason a proxy or a list couldn't be added.
    pub problem: Option<&'static str>,
}

pub const LISTS: [&str; 5] = [
    "https://lists.example/proxies/socks5.txt",
    "https://raw.example/some-user/proxy-list/main/socks5.txt",
    "https://proxy.example/api/v2/export?protocol=socks5&anonymity=elite&format=text",
    "http://free.example/socks5_checked.txt",
    "https://cdn.example/lists/2026/socks5-all.txt?sort=speed&country=<any>",
];
pub const ERRORS: [&str; 3] = [
    "the server answered with 503 Service Unavailable",
    "timed out after 30 seconds",
    "the response is not a list of proxies: \"<!DOCTYPE html>\"",
];

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let admins = [41, 58, 75].map(|at: usize| universe.pilots[at].character.name.as_str());
    let proxies = |seed, count: u64, lists: usize, problem| {
        let rng = &mut Rng::new(seed);
        let added = (0..count)
            .map(|at| {
                let host = match at % 4 {
                    0 => format!(
                        "proxy-{}.example:{}",
                        rng.range(1, 90),
                        rng.range(1024, 9999)
                    ),
                    _ => format!(
                        "10.{}.{}.{}:1080",
                        rng.range(0, 255),
                        rng.range(0, 255),
                        rng.range(1, 254)
                    ),
                };
                Added {
                    id: 12 + at * 3,
                    shown: if at % 3 == 0 {
                        format!("user{}@{host}", rng.range(1, 400))
                    } else {
                        host
                    },
                    added_by: (*rng.pick(&admins)).to_owned(),
                    added_at: NOW - rng.range(3_600, 200 * 86_400) as i64,
                }
            })
            .collect();
        let lists = LISTS[..lists]
            .iter()
            .enumerate()
            .map(|(at, url)| ProxyList {
                id: 2 + at as u64,
                url: (*url).to_owned(),
                added_by: (*rng.pick(&admins)).to_owned(),
                added_at: NOW - rng.range(86_400, 200 * 86_400) as i64,
                size: if at == 3 { 0 } else { rng.range(40, 9_000) },
                fetched_at: (at != 3).then(|| NOW - rng.range(60, 3_600) as i64),
                error: (at % 2 == 1).then(|| (*rng.pick(&ERRORS)).to_owned()),
            })
            .collect();
        Proxies {
            frame: Frame::new("Proxies", addresses::PROXIES),
            added,
            lists,
            problem,
        }
    };

    let route = "/wabbit/proxies";
    pages.push(Page::new(
        "wabbit_proxies",
        route,
        Who::Admin,
        proxies(270, 14, 5, None),
        View::Proxies,
    ));
    pages.push(Page::new(
        "wabbit_proxies_none",
        route,
        Who::Admin,
        proxies(271, 0, 0, None),
        View::Proxies,
    ));
    pages.push(Page::new(
        "wabbit_proxies_not_a_proxy",
        "POST /wabbit/proxies",
        Who::Admin,
        proxies(
            272,
            6,
            0,
            Some("That is not a SOCKS5 proxy. Use socks5://user:password@host:port or host:port."),
        ),
        View::ProxyRefused,
    ));
    pages.push(Page::new(
        "wabbit_proxy_lists_already_added",
        "POST /wabbit/proxies/lists",
        Who::Admin,
        proxies(273, 0, 4, Some("That list has already been added.")),
        View::ProxyListRefused,
    ));
}

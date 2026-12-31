use crate::components::{self, Icon, Sides};
use crate::data::{Rng, Universe};
use crate::feed::loading::{KillEntity, Show};
use crate::routes::Activity;
use crate::{App, Page, Who, feed, fmt, layout};
use gaud::{Html, html, text};

pub struct Corporation {
    id: u64,
    name: String,
    ticker: String,
    member_count: u64,
    closed: bool,
    date_founded: Option<i64>,
    alliance_id: Option<u64>,
    alliance_name: Option<String>,
    activity: Activity,
}

fn show<'a>(cx: &'a App, found: &'a Corporation) -> Html<'a> {
    let activity = &found.activity;
    let id = found.id;
    html!(cx,
        @layout::document(&found.name, false) {
            @components::hero(
                Some(Icon::corporation(id)),
                text!("corporation " (id)),
                &found.name,
                &activity.stats,
                Sides::Both,
            ) {
                div class="flex items-center gap-2" {
                    span class="font-mono text-ink-muted" { "[" (found.ticker) "]" }
                    @if found.closed { @components::gone_tag("closed") }
                }
                @components::facts {
                    @components::fact("Members") { (found.member_count) }
                    @if let Some(founded) = found.date_founded {
                        @components::fact("Founded") { (fmt::date(founded)) }
                    }
                    @if let Some(alliance_id) = found.alliance_id {
                        @components::fact("Alliance") {
                            @components::entity_link(
                                text!("/alliance/" (alliance_id)),
                                text!(
                                    @match &found.alliance_name {
                                        Some(name) => (name),
                                        None => { "#" (alliance_id) }
                                    }
                                ),
                            )
                        }
                    }
                }
            }
            @feed::render(KillEntity::Corporation, id, activity.show, &activity.feed, &activity.around)
        }
    )
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(30);
    let mut corporation = |at: usize, show| {
        let corporation = &universe.corporations[at];
        let alliance = universe.alliance_of(corporation);
        Corporation {
            id: corporation.named.id,
            name: corporation.named.name.clone(),
            ticker: corporation.ticker.clone(),
            member_count: rng.range(1, 4000),
            closed: at.is_multiple_of(3),
            date_founded: (!at.is_multiple_of(4))
                .then(|| 1_150_000_000 + rng.range(0, 500_000_000) as i64),
            alliance_id: alliance.as_ref().map(|alliance| alliance.id),
            alliance_name: alliance.map(|alliance| alliance.name),
            activity: Activity::generate(universe, rng, 1, show, true),
        }
    };

    let route = "/corporation/{id}";
    pages.push(Page::new(
        "corporation",
        route,
        Who::Anonymous,
        corporation(17, Show::All),
        show,
    ));
    pages.push(Page::new(
        "corporation_kills",
        "/corporation/{id}?show=kills",
        Who::Pilot,
        corporation(18, Show::Kills),
        show,
    ));
}

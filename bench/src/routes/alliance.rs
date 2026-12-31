use crate::components::{self, Icon, Sides};
use crate::data::{Rng, Universe};
use crate::feed::loading::{KillEntity, Show};
use crate::routes::Activity;
use crate::{App, Page, Who, feed, fmt, layout};
use gaud::{Html, html, text};

pub struct Alliance {
    id: u64,
    name: String,
    ticker: String,
    date_founded: i64,
    closed: bool,
    executor_corporation_id: Option<u64>,
    executor_name: Option<String>,
    activity: Activity,
}

fn show<'a>(cx: &'a App, found: &'a Alliance) -> Html<'a> {
    let activity = &found.activity;
    let id = found.id;
    html!(cx,
        @layout::document(&found.name, false) {
            @components::hero(
                Some(Icon::alliance(id)),
                text!("alliance " (id)),
                &found.name,
                &activity.stats,
                Sides::Both,
            ) {
                div class="flex items-center gap-2" {
                    span class="font-mono text-ink-muted" { "[" (found.ticker) "]" }
                    @if found.closed { @components::gone_tag("closed") }
                }
                @components::facts {
                    @components::fact("Founded") { (fmt::date(found.date_founded)) }
                    @if let Some(executor_id) = found.executor_corporation_id {
                        @components::fact("Executor corporation") {
                            @components::entity_link(
                                text!("/corporation/" (executor_id)),
                                text!(
                                    @match &found.executor_name {
                                        Some(name) => (name),
                                        None => { "#" (executor_id) }
                                    }
                                ),
                            )
                        }
                    }
                }
            }
            @feed::render(KillEntity::Alliance, id, activity.show, &activity.feed, &activity.around)
        }
    )
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(40);
    let alliance = &universe.alliances[9];
    let executor = universe.corporation(rng);
    let found = Alliance {
        id: alliance.id,
        name: alliance.name.clone(),
        ticker: "U&A".to_owned(),
        date_founded: 1_301_000_000,
        closed: false,
        executor_corporation_id: Some(executor.named.id),
        executor_name: Some(executor.named.name.clone()),
        activity: Activity::generate(universe, rng, 1, Show::All, true),
    };
    pages.push(Page::new(
        "alliance",
        "/alliance/{id}",
        Who::Anonymous,
        found,
        show,
    ));
}

use crate::components::{self, Icon, Sides};
use crate::feed::KillEntity;
use crate::{App, feed, fmt, layout};
use gaud::{Html, html, text};
pub use shared::routes::alliance::*;

pub fn show<'a>(cx: &'a App, found: &'a Alliance) -> Html<'a> {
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

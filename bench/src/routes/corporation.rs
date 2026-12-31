use crate::components::{self, Icon, Sides};
use crate::feed::KillEntity;
use crate::{App, feed, fmt, layout};
use gaud::{Html, html, text};
pub use shared::routes::corporation::*;

pub fn show<'a>(cx: &'a App, found: &'a Corporation) -> Html<'a> {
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

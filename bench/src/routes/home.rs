use crate::components::{self, FIELD, LABEL, SUBMIT};
use crate::{App, feed, layout};
use gaud::{Html, component, html};
pub use shared::routes::home::*;

pub fn show<'a>(cx: &'a App, home: &'a Home) -> Html<'a> {
    html!(cx,
        @layout::document("Home", false) {
            h1 class="sr-only" { "etel, an EVE Online killboard" }
            @feed::render_latest(&home.feed, &home.around) {
                @components::panel("Post killmail", Some(&"by its public ESI URL")) {
                    @post_form()
                }
            }
        }
    )
}

#[component]
fn post_form(cx: &App) -> Html {
    html!(cx,
        form class="flex flex-col gap-1.5 px-4 py-3"
            "hx-on::after:request"="if (ctx.response.status < 400) this.reset()"
            // This is the response for an invalid URL. Any other failure shows the template.
            hx-status:422="swap:innerHTML"
            hx-post="/killmail"
            hx-target="#post-killmail-result" {
            template data-failure {
                @notice(false, "Could not queue that killmail. Try again shortly.")
            }
            label class=<LABEL> for="post-killmail-url" { "ESI killmail URL" }
            div class="flex gap-1.5" {
                input class=<FIELD>
                    id="post-killmail-url"
                    type="text"
                    name="url"
                    placeholder="https://esi.evetech.net/killmails/..."
                    required;
                button class=<SUBMIT> type="submit" { "queue" }
            }
            div id="post-killmail-result" {}
        }
    )
}

pub fn feed_only<'a>(cx: &'a App, home: &'a Home) -> Html<'a> {
    html!(cx, @feed::latest_section(&home.feed))
}

/// The answer to a posted killmail, which the form swaps in.
pub fn post_killmail<'a>(cx: &'a App, killmail_id: &'a u64) -> Html<'a> {
    html!(cx, @notice(true, &format!("Queued killmail {killmail_id}.")))
}

#[component]
fn notice(cx: &App, ok: bool, message: &str) -> Html {
    html!(cx, p."font-mono text-xs".@if ok { "text-kill" } @else { "text-loss" } { (message) })
}

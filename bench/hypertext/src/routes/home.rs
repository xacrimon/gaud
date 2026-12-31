use crate::components::{FIELD, LABEL, Panel, SUBMIT};
use crate::feed::{LatestFeed, LatestSection};
use crate::layout::Document;
use crate::prelude::*;
use shared::App;
pub use shared::routes::home::*;

pub fn show(cx: &App, home: &Home) -> impl Renderable {
    maud! {
        Document cx=cx page_title="Home" full_width=false {
            h1 class="sr-only" { "etel, an EVE Online killboard" }
            LatestFeed feed=(&home.feed) around=(&home.around) {
                Panel heading="Post killmail" note="by its public ESI URL" { PostForm; }
            }
        }
    }
}

#[component]
fn post_form() -> impl Renderable {
    maud! {
        form class="flex flex-col gap-1.5 px-4 py-3"
            hx-on::after:request="if (ctx.response.status < 400) this.reset()"
            // This is the response for an invalid URL. Any other failure shows the template.
            hx-status:422="swap:innerHTML"
            hx-post="/killmail"
            hx-target="#post-killmail-result" {
            template data-failure {
                Notice ok=false { "Could not queue that killmail. Try again shortly." }
            }
            label class=(LABEL) for="post-killmail-url" { "ESI killmail URL" }
            div class="flex gap-1.5" {
                input class=(FIELD)
                    id="post-killmail-url"
                    type="text"
                    name="url"
                    placeholder="https://esi.evetech.net/killmails/..."
                    required;
                button class=(SUBMIT) type="submit" { "queue" }
            }
            div id="post-killmail-result" {}
        }
    }
}

pub fn feed_only(home: &Home) -> impl Renderable {
    maud! { LatestSection feed=(&home.feed); }
}

/// The answer to a posted killmail, which the form swaps in.
pub fn post_killmail(killmail_id: u64) -> impl Renderable {
    maud! { Notice ok=true { "Queued killmail " (killmail_id) "." } }
}

#[component]
fn notice<R: Renderable>(ok: bool, children: &R) -> impl Renderable {
    maud! { p."font-mono text-xs".text-kill[ok].text-loss[!ok] { (children) } }
}

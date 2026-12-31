use crate::components::{self, FIELD, LABEL, SUBMIT};
use crate::{feed, layout};
use maud::{ToHtml, html_lazy};
use shared::App;
pub use shared::routes::home::*;

pub fn show(app: &App, home: &Home) -> impl ToHtml {
    let panel = components::panel("Post killmail", "by its public ESI URL", post_form());

    layout::document(
        app,
        "Home",
        false,
        html_lazy! {
            h1 class="sr-only" { "etel, an EVE Online killboard" }
            (feed::render_latest(&home.feed, &home.around, &panel))
        },
    )
}

fn post_form() -> impl ToHtml {
    html_lazy! {
        form class="flex flex-col gap-1.5 px-4 py-3"
            hx-on::after:request="if (ctx.response.status < 400) this.reset()"
            // This is the response for an invalid URL. Any other failure shows the template.
            hx-status:422="swap:innerHTML"
            hx-post="/killmail"
            hx-target="#post-killmail-result" {
            template data-failure {
                (notice(false, "Could not queue that killmail. Try again shortly."))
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

/// The answer to a posted killmail, which the form swaps in.
pub fn post_killmail(killmail_id: u64) -> impl ToHtml {
    html_lazy! {
        (notice(true, format_args!("Queued killmail {killmail_id}.")))
    }
}

fn notice(ok: bool, message: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        p.font-mono.text-xs.text-kill[ok].text-loss[!ok] { (message) }
    }
}

use crate::components::{self, FIELD, LABEL, SUBMIT};
use crate::{feed, layout};
use maud::{Html, html};
use shared::App;
pub use shared::routes::home::*;

pub fn show(app: &App, home: &Home) -> Html {
    let panel = components::panel(
        "Post killmail",
        Some(html! { "by its public ESI URL" }),
        post_form(),
    );

    layout::document(
        app,
        "Home",
        false,
        html! {
            h1 class="sr-only" { "etel, an EVE Online killboard" }
            (feed::render_latest(&home.feed, &home.around, panel))
        },
    )
}

fn post_form() -> Html {
    html! {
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
pub fn post_killmail(killmail_id: u64) -> Html {
    notice(true, format_args!("Queued killmail {killmail_id}."))
}

fn notice(ok: bool, message: impl maud::ToHtml) -> Html {
    html! {
        p.font-mono.text-xs.text-kill[ok].text-loss[!ok] { (message) }
    }
}

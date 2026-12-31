use crate::{App, layout};
use gaud::{Html, html};
pub use shared::routes::errors::*;

pub fn error_page<'a>(cx: &'a App, problem: &'a Problem) -> Html<'a> {
    html!(cx,
        @layout::document(problem.heading, false) {
            section class="px-4 py-16" {
                p class="font-mono text-accent" { (problem.status) }
                h1 class="mt-1 text-2xl font-semibold text-ink-strong" { (problem.heading) }
                p class="mt-2 text-ink-muted" { (problem.detail) }
                a class="mt-5 inline-block font-mono text-xs text-accent hover:text-accent-strong"
                    href="/" { "back to the board" }
            }
        }
    )
}

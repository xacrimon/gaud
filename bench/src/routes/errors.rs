use crate::{App, Page, Who, layout};
use gaud::{Html, html};

pub struct Problem {
    status: u16,
    heading: &'static str,
    detail: &'static str,
}

fn error_page<'a>(cx: &'a App, problem: &'a Problem) -> Html<'a> {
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

pub fn add(pages: &mut Vec<Page>) {
    let not_found = Problem {
        status: 404,
        heading: "Not found",
        detail: "Nothing on the board matches that address.",
    };
    let broke = Problem {
        status: 500,
        heading: "Something broke",
        detail: "The board hit an unexpected error. Try again in a moment.",
    };
    pages.push(Page::new(
        "not_found",
        "any, 404",
        Who::Pilot,
        not_found,
        error_page,
    ));
    pages.push(Page::new(
        "server_error",
        "any, 500",
        Who::Anonymous,
        broke,
        error_page,
    ));
}

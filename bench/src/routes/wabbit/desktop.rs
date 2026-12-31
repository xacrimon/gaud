//! The markup that the script needs on every wabbit page to show desktop alerts.

use super::addresses;
use crate::App;
use gaud::{Html, component, html};

const BUTTON: &str = "font-mono text-xs text-ink-muted hover:text-accent";

/// Returns the value of `data-wants`, which is empty, `alerts` or `alerts sound`.
///
/// `subscriptions` has an entry for each ruleset the viewer subscribes to, which is true if
/// they want sound.
fn wants(subscriptions: &[bool]) -> &'static str {
    match subscriptions {
        [] => "",
        with if with.contains(&true) => "alerts sound",
        _ => "alerts",
    }
}

/// Renders the part of the bar where the script explains why the browser can't show alerts.
#[component]
pub fn status(cx: &App, subscriptions: &[bool]) -> Html {
    html!(cx,
        p class="ml-auto font-mono text-xs text-loss"
            hidden
            data-alerts="/api/wabbit/alerts"
            data-list=(addresses::ALERTS)
            data-wants=(wants(subscriptions)) {
            span data-problem {}
            button class="ml-2 text-accent hover:text-accent-strong" type="button" data-allow {
                "allow"
            }
        }
    )
}

/// Renders the new subscriptions for a fragment that changed them.
#[component]
pub fn wanted(cx: &App, subscriptions: &[bool]) -> Html {
    html!(cx, span hidden data-wants=(wants(subscriptions)) {})
}

#[component]
pub fn test_button(cx: &App) -> Html {
    html!(cx, button class=(BUTTON) type="button" data-test-alert { "send me a test alert" })
}

/// Renders the container for popups, their template and the script.
#[component]
pub fn popups(cx: &App, script_url: &str) -> Html {
    html!(cx,
        div class="fixed right-3 bottom-3 z-20 flex w-96 max-w-[calc(100vw-1.5rem)] flex-col gap-2"
            role="status"
            data-popups {}
        template data-popup {
            div class="border border-accent bg-surface px-3 py-2 font-mono text-xs" {
                div class="flex justify-between gap-3" {
                    span class="font-semibold wrap-anywhere text-accent" data-ruleset {}
                    button class=(BUTTON) type="button" data-close { "close" }
                }
                ul {
                    li class="mt-1 wrap-anywhere text-ink-muted" {
                        span data-rule {}
                        " "
                        a class="text-ink-strong hover:text-accent" data-text {}
                    }
                }
            }
        }
        script type="module" src=(script_url) {}
    )
}

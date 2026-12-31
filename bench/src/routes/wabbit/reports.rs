//! The buttons that report who is at a place to the sites that pilots use to share that.

use crate::App;
use gaud::{Html, component, html};

pub const SITES: [&str; 2] = ["localthreat.xyz", "dscan.info"];

/// Renders a button for each site. `action` is where the form posts, which the caller only
/// has if there is somebody to report.
#[component]
pub fn buttons(cx: &App, action: &str) -> Html {
    html!(cx,
        form class="flex gap-x-4" method="post" action=(action) target="_blank" {
            @for site in SITES {
                button class="font-mono text-xs text-ink-muted hover:text-accent"
                    type="submit"
                    name="site"
                    value=(site) { (site) }
            }
        }
    )
}

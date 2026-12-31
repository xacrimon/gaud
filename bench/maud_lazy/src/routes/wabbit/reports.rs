//! The buttons that report who is at a place to the sites that pilots use to share that.

use maud::{ToHtml, html_lazy};
pub use shared::routes::wabbit::reports::*;

/// Renders a button for each site. `action` is where the form posts, which the caller only
/// has if there is somebody to report.
pub fn buttons(action: &str) -> impl ToHtml {
    html_lazy! {
        form class="flex gap-x-4" method="post" action=(action) target="_blank" {
            @for site in SITES {
                button class="font-mono text-xs text-ink-muted hover:text-accent"
                    type="submit"
                    name="site"
                    value=(site) { (site) }
            }
        }
    }
}

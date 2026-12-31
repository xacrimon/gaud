//! The page of a system's local, with who is there now and past visits.

use super::filter_fields::Asked;
use super::filters::{Kind, Source, Typed};
use super::frame::Frame;
use super::grid_list::{self, Watch};
use super::visit_view::{self, Came, History, LIMIT, Make, Row, Visit};
use super::{addresses, frame};
use crate::components;
use crate::data::{NOW, Rng, System, Universe};
use crate::{App, Page, Who, fmt};
use gaud::{Html, component, html};
use std::cmp::Reverse;

/// A system where we currently know who is there.
struct Live {
    since: i64,
    count: u64,
}

pub struct Local {
    frame: Frame,
    system: System,
    /// `None` if the system isn't being watched.
    live: Option<Live>,
    /// The names of our characters in the system.
    by: Vec<String>,
    history: History,
    /// The grids being watched in the system.
    watches: Vec<Watch>,
}

fn show<'a>(cx: &'a App, shown: &'a Local) -> Html<'a> {
    html!(cx, @frame::page(&shown.frame) { @render(shown) })
}

/// Renders the partials of the stream that keeps the first page of a system up to date.
fn news<'a>(cx: &'a App, shown: &'a Local) -> Html<'a> {
    visit_view::news(cx, &shown.history, there(cx, shown), rows(cx, shown))
}

#[component]
fn render(cx: &App, shown: &Local) -> Html {
    let system = &shown.system;
    let grids: Vec<(&str, String)> = shown
        .watches
        .iter()
        .map(|watch| (watch.name.as_str(), addresses::grid(watch.structure_id)))
        .collect();
    let note = html!(cx,
        @frame::system(system, None, None)
        @frame::elsewhere(system.id, &grids)
    );
    let visits = visit_view::render(
        cx,
        &shown.history,
        there(cx, shown),
        rows(cx, shown),
        Source::Local,
        true,
    );

    html!(cx,
        @components::section_head_with("local", Some(note.by_ref()), None)
        (visits)
    )
}

#[component]
fn there(cx: &App, shown: &Local) -> Html {
    let (history, by) = (&shown.history, shown.by.join(", "));

    let Some(live) = &shown.live else {
        if !shown.by.is_empty() {
            let are = if shown.by.len() == 1 { "is" } else { "are" };
            let note = html!(cx, (by) " " (are) " there");
            return html!(cx,
                @visit_view::panel("in system", note.by_ref(), None) {
                    @components::empty("EVE doesn't show who is in this system.")
                }
            );
        }

        let report = visit_view::report_buttons(cx, history);
        let note = html!(cx,
            span class="text-loss" { "not watched right now" }
            // These visits are ended if the system stays unwatched for too long.
            @if !history.there.is_empty() {
                ", " (visit_view::pilots(history, None)) " when last watched, at "
                (fmt::timestamp(history.watched.until))
            }
        );
        return html!(cx,
            @visit_view::panel("in system", note.by_ref(), report.as_ref().map(Html::by_ref)) {
                @if history.there.is_empty() {
                    @components::empty("We can't see who is there without a character in the system.")
                } @else {
                    @groups(shown)
                }
            }
        );
    };

    let nobody = if history.asked.is_everything() {
        "Nobody else."
    } else {
        "Nobody matches the filter."
    };
    let report = visit_view::report_buttons(cx, history);
    let note = html!(cx,
        "besides " (by) ", "
        span class="text-kill" { "watched" }
        " since " (fmt::timestamp(live.since))
    );
    html!(cx,
        @visit_view::panel(
            &format!("in system: {}", visit_view::pilots(history, Some(live.count))),
            note.by_ref(),
            report.as_ref().map(Html::by_ref),
        ) {
            @if history.there.is_empty() {
                @components::empty(nobody)
            } @else {
                @groups(shown)
            }
        }
    )
}

/// The alliance of a pilot, or their corporation if it isn't in one.
///
/// Pilots whose corporation is unknown also share a group.
#[derive(PartialEq)]
struct Group<'a> {
    /// `None` if the corporation is unknown.
    href: Option<String>,
    name: &'a str,
    militia: Option<&'a str>,
}

impl<'a> Group<'a> {
    fn of(visit: &'a Visit) -> Self {
        let militia = visit.militia.as_deref();

        let Some(group) = visit_view::group(&visit.pilot) else {
            return Group {
                href: None,
                name: "unknown corporation",
                militia,
            };
        };

        let kind = if visit.pilot.alliance.is_none() {
            "corporation"
        } else {
            "alliance"
        };
        Group {
            href: Some(format!("/{kind}/{}", group.id)),
            name: &group.name,
            militia,
        }
    }
}

/// Renders the pilots by group, with the largest group first.
///
/// Pilots who are the only one of their group are put together at the end. The latest
/// arrivals come first within each group.
#[component]
fn groups(cx: &App, shown: &Local) -> Html {
    let mut groups: Vec<(Group<'_>, Vec<&Visit>)> = Vec::new();

    for visit in &shown.history.there {
        let group = Group::of(visit);
        match groups.iter_mut().find(|(found, _)| *found == group) {
            Some((_, visits)) => visits.push(visit),
            None => groups.push((group, vec![visit])),
        }
    }

    let (mut several, alone): (Vec<_>, Vec<_>) =
        groups.into_iter().partition(|(_, visits)| visits.len() > 1);
    several.sort_by_key(|(group, visits)| (Reverse(visits.len()), group.name));
    let alone: Vec<&Visit> = alone.into_iter().map(|(_, visits)| visits[0]).collect();

    html!(cx,
        div class="border-b border-line font-mono text-xs" {
            @for (group, visits) in &several {
                @members(shown, visits) {
                    @if let Some(href) = &group.href {
                        a class="text-ink hover:text-accent" href=(href) { (group.name) }
                    } @else {
                        span class="text-ink-muted" { (group.name) }
                    }
                    @if let Some(militia) = group.militia {
                        p class="text-ink-muted" { (militia) }
                    }
                }
            }
            @if !alone.is_empty() {
                @members(shown, &alone) {
                    span class="text-ink-muted" { "one per group" }
                }
            }
        }
    )
}

/// Renders the pilots of a group after its size and `name`.
#[component]
fn members(cx: &App, shown: &Local, visits: &[&Visit], name: Html) -> Html {
    let watched = &shown.history.watched;

    html!(cx,
        div class="grid gap-x-4 gap-y-0.5 border-b border-line-soft px-4 py-1.5 last:border-0 \
                   md:grid-cols-[16rem_1fr]" {
            div class="flex items-baseline gap-2" {
                span class="w-6 shrink-0 text-right text-ink-strong" { (visits.len()) }
                div { (name) }
            }
            div class="flex flex-wrap gap-x-4 gap-y-0.5 max-md:pl-8" {
                @for visit in visits {
                    // This is the only place that shows the group of a pilot who is alone in it.
                    span title=[visit_view::group(&visit.pilot).map(|group| &group.name)] {
                        @visit_view::pilot(&visit.pilot)
                        span class="text-ink-muted" { " " (watched.stay(visit)) }
                    }
                }
            }
        }
    )
}

fn rows<'a>(cx: &'a App, shown: &'a Local) -> Vec<Row<'a>> {
    shown
        .history
        .visits
        .iter()
        .map(|visit| row(cx, visit))
        .collect()
}

fn row<'a>(cx: &'a App, visit: &'a Visit) -> Row<'a> {
    let group = visit_view::group(&visit.pilot).map(|group| group.name.as_str());
    let about: Vec<&str> = group.into_iter().chain(visit.militia.as_deref()).collect();
    let about = about.join(", ");

    Row {
        visit,
        about: html!(cx, (about)),
        came: (visit.came != Came::WasThere).then(|| format!("at {}", time(visit))),
        went: None,
    }
}

/// Formats when a pilot arrived, including the date unless they left on the same day.
fn time(visit: &Visit) -> String {
    let day = |at: i64| at.div_euclid(86_400);

    match visit.left_at {
        Some(left_at) if day(left_at) == day(visit.arrived_at) => {
            fmt::time_of_day(visit.arrived_at).to_string()
        }
        _ => fmt::timestamp(visit.arrived_at).to_string(),
    }
}

/// What the generator puts on the page of a system.
struct Wanted {
    asked: Asked,
    /// How many of our characters are in the system.
    by: usize,
    /// Whether EVE lists the pilots in the system.
    listed: bool,
    there: usize,
    visits: usize,
    more: bool,
    breaks: usize,
}

fn generate(universe: &Universe, rng: &mut Rng, wanted: Wanted) -> Local {
    let system = universe.system(rng);
    let path = addresses::local(system.id);
    let watched = wanted.by > 0 && wanted.listed;
    let everything = wanted.asked.is_everything();
    let by: Vec<String> = (0..wanted.by)
        .map(|_| {
            universe.pilots[rng.index(universe.pilots.len())]
                .character
                .name
                .clone()
        })
        .collect();
    let watches = (0..rng.range(0, 3).min(wanted.by as u64))
        .map(|at| Watch {
            character_name: by[at as usize].clone(),
            structure_id: grid_list::structure_id(rng),
            name: grid_list::structure_name(rng, &system.name),
            ended_at: None,
        })
        .collect();
    let make = Make {
        grid: false,
        there: wanted.there,
        visits: wanted.visits,
        more: wanted.more,
        breaks: wanted.breaks,
        watched,
    };

    Local {
        frame: Frame::new(format!("Local, {}", system.name), path.clone()),
        live: watched.then(|| Live {
            since: NOW - rng.range(600, 2 * 86_400) as i64,
            // With a filter, only some of the pilots are listed.
            count: wanted.there as u64 + if everything { 0 } else { rng.range(5, 80) },
        }),
        by,
        history: History::generate(universe, rng, path, wanted.asked, make),
        watches,
        system,
    }
}

/// Makes up a filter like one a user would type on the page of a system.
fn filtered() -> Asked {
    Asked {
        typed: Typed {
            kinds: vec![Kind::EnteredSystem],
            alliances: "Cobalt Federation, Jade <Pact>".to_owned(),
            corporations: "Quiet Mining & Salvage".to_owned(),
            ..Typed::default()
        },
        ..Asked::default()
    }
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(330);
    let route = "/wabbit/local/{id}";
    let mut local = |wanted| generate(universe, rng, wanted);

    pages.push(Page::new(
        "wabbit_local_system",
        route,
        Who::User,
        local(Wanted {
            asked: Asked::default(),
            by: 2,
            listed: true,
            there: 46,
            visits: LIMIT,
            more: true,
            breaks: 2,
        }),
        show,
    ));

    let mut asked = filtered();
    asked.scrolled.period.until = fmt::local_input(NOW - 3600);
    asked.scrolled.before = visit_view::cursor(NOW - 93_000, 498_112);
    pages.push(Page::new(
        "wabbit_local_system_filtered_page_2",
        route,
        Who::User,
        local(Wanted {
            asked,
            by: 1,
            listed: true,
            there: 0,
            visits: LIMIT,
            more: false,
            breaks: 0,
        }),
        show,
    ));

    pages.push(Page::new(
        "wabbit_local_system_filtered",
        route,
        Who::User,
        local(Wanted {
            asked: filtered(),
            by: 1,
            listed: true,
            there: 0,
            visits: 0,
            more: false,
            breaks: 0,
        }),
        show,
    ));

    pages.push(Page::new(
        "wabbit_local_system_hidden",
        route,
        Who::User,
        local(Wanted {
            asked: Asked::default(),
            by: 3,
            listed: false,
            there: 0,
            visits: 22,
            more: false,
            breaks: 1,
        }),
        show,
    ));

    pages.push(Page::new(
        "wabbit_local_system_unwatched",
        route,
        Who::User,
        local(Wanted {
            asked: Asked::default(),
            by: 0,
            listed: true,
            there: 13,
            visits: 34,
            more: false,
            breaks: 3,
        }),
        show,
    ));

    pages.push(Page::new(
        "wabbit_local_system_live",
        "/_/wabbit/local/{id}/live",
        Who::User,
        local(Wanted {
            asked: Asked::default(),
            by: 1,
            listed: true,
            there: 21,
            visits: LIMIT,
            more: true,
            breaks: 0,
        }),
        news,
    ));
}

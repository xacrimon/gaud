use crate::components::{self, Icon, Sides};
use crate::data::{Named, Rng, Universe};
use crate::feed::loading::{Feed, KillEntity, Show};
use crate::routes::Activity;
use crate::{App, Page, Who, feed, fmt, layout};
use gaud::{Fixed, Html, component, html, text};

pub struct Character {
    id: u64,
    name: String,
    security_status: Option<f64>,
    birthday: i64,
    corporation: Named,
    alliance_id: Option<u64>,
    /// `None` if the alliance hasn't been fetched yet.
    alliance_name: Option<String>,
    deleted: bool,
    activity: Activity,
}

fn show<'a>(cx: &'a App, found: &'a Character) -> Html<'a> {
    let activity = &found.activity;

    html!(cx,
        @layout::document(&found.name, false) {
            @hero(found)
            @feed::render(KillEntity::Character, found.id, activity.show, &activity.feed, &activity.around)
        }
    )
}

#[component]
fn hero(cx: &App, character: &Character) -> Html {
    let id = character.id;
    html!(cx,
        @components::hero(
            Some(Icon::character(id)),
            text!("character " (id)),
            &character.name,
            &character.activity.stats,
            Sides::Both,
        ) {
            @if character.deleted {
                div class="flex" { @components::gone_tag("deleted") }
            }
            @components::logo_link(
                Icon::corporation(character.corporation.id),
                text!("/corporation/" (character.corporation.id)),
                &character.corporation.name,
            )
            @if let Some(alliance_id) = character.alliance_id {
                @components::logo_link(
                    Icon::alliance(alliance_id),
                    text!("/alliance/" (alliance_id)),
                    // The alliance may not have been fetched yet.
                    text!(
                        @match &character.alliance_name {
                            Some(name) => (name),
                            None => { "#" (alliance_id) }
                        }
                    ),
                )
            }
            @components::facts {
                @components::fact("Security") {
                    span class="font-mono" {
                        @match character.security_status {
                            Some(status) => (Fixed(status, 2)),
                            None => "Unknown",
                        }
                    }
                }
                @components::fact("Born") { span class="font-mono" { (fmt::date(character.birthday)) } }
            }
        }
    )
}

fn feed_only<'a>(cx: &'a App, found: &'a Character) -> Html<'a> {
    let activity = &found.activity;
    html!(cx, @feed::entity_section(KillEntity::Character, found.id, activity.show, &activity.feed))
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(20);
    let mut character = |at: usize, page, show| {
        let pilot = &universe.pilots[at];
        let corporation = &universe.corporations[pilot.corporation];
        let alliance = universe.alliance_of(corporation);
        Character {
            id: pilot.character.id,
            name: pilot.character.name.clone(),
            security_status: (!at.is_multiple_of(5)).then(|| rng.unit() * 15.0 - 10.0),
            birthday: 1_100_000_000 + rng.range(0, 600_000_000) as i64,
            corporation: corporation.named.clone(),
            alliance_id: alliance.as_ref().map(|alliance| alliance.id),
            alliance_name: alliance
                .filter(|_| !at.is_multiple_of(4))
                .map(|alliance| alliance.name),
            deleted: at.is_multiple_of(7),
            activity: Activity::generate(universe, rng, page, show, true),
        }
    };

    let route = "/character/{id}";
    pages.push(Page::new(
        "character",
        route,
        Who::Anonymous,
        character(3, 1, Show::All),
        show,
    ));
    pages.push(Page::new(
        "character_losses_page_4",
        "/character/{id}/page/{page}?show=losses",
        Who::Pilot,
        character(14, 4, Show::Losses),
        show,
    ));
    let mut quiet = character(35, 1, Show::Kills);
    quiet.activity.feed = Feed {
        entries: Vec::new(),
        page: 1,
        more: false,
    };
    quiet.activity.around.top_kills.clear();
    quiet.activity.around.lists.alliances.clear();
    quiet.activity.around.lists.systems.clear();
    quiet.activity.around.hours = [0; 24];
    pages.push(Page::new(
        "character_without_kills",
        route,
        Who::Pilot,
        quiet,
        show,
    ));
    pages.push(Page::new(
        "character_feed_part",
        "/_/character/{id}/feed",
        Who::Anonymous,
        character(8, 2, Show::All),
        feed_only,
    ));
}

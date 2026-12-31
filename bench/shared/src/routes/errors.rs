use crate::{Page, View, Who};

pub struct Problem {
    pub status: u16,
    pub heading: &'static str,
    pub detail: &'static str,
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
        View::Problem,
    ));
    pages.push(Page::new(
        "server_error",
        "any, 500",
        Who::Anonymous,
        broke,
        View::Problem,
    ));
}

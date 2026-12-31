use super::addresses;
use super::frame::Frame;
use crate::data::{NOW, Rng, Role, Universe};
use crate::{Page, View, Who};

// ESI doesn't look up names longer than this.
pub const MAX_NAME: u32 = 100;

pub struct User {
    pub character_id: u64,
    pub name: String,
    pub role: Role,
    pub added_at: i64,
    /// The name of the admin who added them. `None` for the first admin.
    pub added_by: Option<String>,
}

pub struct Users {
    pub frame: Frame,
    pub added: Vec<User>,
    /// The reason a character couldn't be added.
    pub problem: Option<String>,
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let users = |seed, problem: Option<String>| {
        let rng = &mut Rng::new(seed);
        let admins: Vec<&str> = (0..3)
            .map(|at| universe.pilots[41 + at * 17].character.name.as_str())
            .collect();
        let mut added: Vec<User> = (0..46)
            .map(|at| {
                let pilot = &universe.pilots[(at * 7 + 41) % universe.pilots.len()];
                User {
                    character_id: pilot.character.id,
                    name: pilot.character.name.clone(),
                    role: if at % 17 == 0 {
                        Role::Admin
                    } else {
                        Role::User
                    },
                    added_at: NOW - rng.range(3_600, 400 * 86_400) as i64,
                    added_by: (at != 0).then(|| (*rng.pick(&admins)).to_owned()),
                }
            })
            .collect();
        added.sort_by(|a, b| a.name.cmp(&b.name));
        Users {
            frame: Frame::new("Users", addresses::USERS),
            added,
            problem,
        }
    };

    pages.push(Page::new(
        "wabbit_users",
        "/wabbit/users",
        Who::Admin,
        users(290, None),
        View::Users,
    ));
    let problem = format!(
        "{} has already been added.",
        universe.pilots[48].character.name
    );
    pages.push(Page::new(
        "wabbit_users_already_added",
        "POST /wabbit/users",
        Who::Admin,
        users(291, Some(problem)),
        View::UserRefused,
    ));
}

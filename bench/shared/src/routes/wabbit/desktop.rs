/// Returns the value of `data-wants`, which is empty, `alerts` or `alerts sound`.
///
/// `subscriptions` has an entry for each ruleset the viewer subscribes to, which is true if
/// they want sound.
pub fn wants(subscriptions: &[bool]) -> &'static str {
    match subscriptions {
        [] => "",
        with if with.contains(&true) => "alerts sound",
        _ => "alerts",
    }
}

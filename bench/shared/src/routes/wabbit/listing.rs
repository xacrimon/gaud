pub const CELL: &str = "px-4 py-1.5 text-left font-mono text-xs";

/// The classes of a form above a list.
pub const ADDING: &str = "flex flex-col gap-1.5 border-b border-line px-4 py-3";

/// A form with a single text field that adds an entry to the list in `target`.
pub struct AddForm<'a> {
    pub post: &'a str,
    pub target: &'a str,
    pub name: &'a str,
    pub title: &'a str,
    pub placeholder: &'a str,
    pub max_length: u32,
    pub submit: &'a str,
    /// See `failure`.
    pub on_failure: &'a str,
    /// See `posting`.
    pub problems: &'a [u16],
}

use crate::Buffer;
use core::fmt;

/// A set of attributes that an element is given with `..attrs`, which is what
/// [`attrs!`](crate::attrs) makes and what a component takes to be handed
/// the ones in the `[ ]` of `@name[..]`.
///
/// ```
/// use gaud::{Attrs, Html, Scope, component, html};
///
/// #[component]
/// fn cell(cx: &Scope, attrs: Attrs, content: &Html) -> Html {
///     html!(cx, td.cell ..attrs { (content) })
/// }
///
/// let cx = &Scope::new();
/// let wide = true;
/// let page = html!(cx, @cell { "Lyra" } @cell[.wide[wide] colspan=2] { "Bon Bon" });
/// assert_eq!(
///     page.render(),
///     "<td class=\"cell\">Lyra</td><td class=\"cell wide\" colspan=\"2\">Bon Bon</td>",
/// );
/// ```
///
/// Its classes are added to the ones that the element has, and the rest is
/// written where the `..` is. Only classes are joined, so an attribute that
/// the element has as well is there twice, and a browser keeps the first.
///
/// The values in it are rendered each time it's put on an element, and not
/// when it's made.
///
/// A call that has no `[ ]` hands the component [`Attrs::NONE`].
#[derive(Clone, Copy)]
pub struct Attrs<'a> {
    /// Most calls of a component hand it no attributes. That's a `None`, so
    /// that they only pay for a branch.
    #[doc(hidden)]
    pub __gaud_write: Option<&'a (dyn Write + 'a)>,
}

/// What an [`Attrs`] points to.
pub trait Write: Sync {
    /// Writes the classes with a space in front of each if `classes` is
    /// set, and everything else if not.
    fn write(&self, buf: &mut Buffer, classes: bool);
}

/// What `attrs!` makes, which is the sets that are spread into it and a
/// closure that's handed them.
pub struct Set<'a, F, const N: usize>(pub [Attrs<'a>; N], pub F);

impl<F, const N: usize> Write for Set<'_, F, N>
where
    F: Fn(&mut Buffer, bool, &[Attrs]) + Sync,
{
    #[inline]
    fn write(&self, buf: &mut Buffer, classes: bool) {
        (self.1)(buf, classes, &self.0);
    }
}

impl Attrs<'_> {
    /// No attributes.
    pub const NONE: Attrs<'static> = Attrs { __gaud_write: None };

    #[doc(hidden)]
    #[inline]
    pub fn __gaud_is_none(&self) -> bool {
        self.__gaud_write.is_none()
    }

    #[doc(hidden)]
    #[inline]
    pub fn __gaud_classes(&self, buf: &mut Buffer) {
        if let Some(set) = self.__gaud_write {
            set.write(buf, true);
        }
    }

    #[doc(hidden)]
    #[inline]
    pub fn __gaud_rest(&self, buf: &mut Buffer) {
        if let Some(set) = self.__gaud_write {
            set.write(buf, false);
        }
    }
}

impl Default for Attrs<'_> {
    fn default() -> Self {
        Attrs::NONE
    }
}

impl fmt::Debug for Attrs<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Attrs").finish_non_exhaustive()
    }
}

/// Starts a `class` that's only there if a class is written before
/// [`close_class`], each with a space in front. Returns what that's given.
pub fn open_class(buf: &mut Buffer) -> usize {
    buf.open_class()
}

pub fn close_class(buf: &mut Buffer, start: usize) {
    buf.close_class(start);
}

/// Writes the `class` of an element that has none of its own, which is only
/// there if one of `attrs` has a class.
pub fn spread_class(buf: &mut Buffer, attrs: &[Attrs]) {
    let start = buf.open_class();
    for attrs in attrs {
        attrs.__gaud_classes(buf);
    }
    buf.close_class(start);
}

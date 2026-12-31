//! The elements that templates are checked against, which are those of HTML and the ones we
//! use that aren't part of it.

use hypertext::define_elements;
use hypertext::validation::AttributeNamespace;
use hypertext::validation::attributes::GlobalAttributes;
pub use hypertext::validation::hypertext_elements::*;

define_elements! {
    /// The root of a drawing.
    svg {
        width
        height
        viewBox
        preserveAspectRatio
    }

    /// Shapes that are only drawn where something refers to them.
    defs

    /// Shapes that cut off what is outside of them.
    clipPath

    circle {
        cx
        cy
        r
        stroke_width
    }

    path {
        d
        stroke
        stroke_width
        stroke_linejoin
        vector_effect
    }

    /// An image inside of a drawing.
    image {
        href
        x
        y
        width
        height
        clip_path
    }

    /// A part of a response that htmx puts in a target of its own.
    hx_partial
}

/// The attributes of htmx that `HtmxAttributes` doesn't have yet.
#[allow(non_upper_case_globals)]
pub trait StreamAttributes: GlobalAttributes {
    /// What to do with a response that has the status after the colon.
    const hx_status: AttributeNamespace = AttributeNamespace;

    /// Connects to a stream of server-sent events.
    const hx_sse: AttributeNamespace = AttributeNamespace;
}

impl<T: GlobalAttributes> StreamAttributes for T {}

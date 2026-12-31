//! What a module with templates needs, with our own elements in place of the default ones.

pub use crate::hypertext_elements::{self, StreamAttributes as _};
pub use hypertext::context::AttributeValue;
pub use hypertext::prelude::*;
pub use hypertext::{attribute_borrow, maud_borrow};

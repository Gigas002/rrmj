//! Styled text bundle from [`Theme`] and [`Role`].

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::tokens::typography::{Role, Theme};

/// Creates a non-pickable text bundle styled with `role` and `color`.
pub fn label(theme: &Theme, role: Role, value: impl Into<String>, color: Color) -> impl Bundle {
    (
        Text::new(value),
        theme.font(role),
        TextColor(color),
        Pickable::IGNORE,
    )
}

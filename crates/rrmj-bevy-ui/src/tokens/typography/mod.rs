//! Typography roles and installed font [`Theme`] resource (Penpot `01 Tokens`).

#[cfg(test)]
mod tests;

use bevy::prelude::*;
use bevy::text::FontWeight;

/// Semantic type roles shared by labels, headings, controls, and scores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Main menu wordmark (`64 px`).
    Title,
    /// Screen / dialog heading (`30 px`).
    Heading,
    /// Menu / primary action (`20 px`).
    Action,
    /// Body text and form labels (`16 px`).
    Body,
    /// Supporting hints and status bar (`14 px`).
    Note,
    /// Compact badge / micro-heading (`12 px`).
    Label,
    /// Monospace scores, wall count, timers (`18 px`).
    Score,
}

/// Installed font handles. Default handles fall back to Bevy's built-in font.
#[derive(Resource, Default, Clone)]
pub struct Theme {
    /// Display & heading serif handle.
    pub serif: Handle<Font>,
    /// UI body sans-serif handle.
    pub sans: Handle<Font>,
    /// Numeric score / timer monospace handle.
    pub mono: Handle<Font>,
}

impl Theme {
    /// Resolves a Penpot type role into a Bevy [`TextFont`].
    pub fn font(&self, role: Role) -> TextFont {
        let (face, size, weight) = match role {
            Role::Title => (&self.serif, 64.0, 700),
            Role::Heading => (&self.serif, 30.0, 600),
            Role::Action => (&self.serif, 20.0, 600),
            Role::Body => (&self.sans, 16.0, 400),
            Role::Note => (&self.sans, 14.0, 400),
            Role::Label => (&self.sans, 12.0, 700),
            Role::Score => (&self.mono, 18.0, 700),
        };
        TextFont {
            font: face.clone().into(),
            font_size: FontSize::Px(size),
            weight: FontWeight(weight),
            ..default()
        }
    }
}

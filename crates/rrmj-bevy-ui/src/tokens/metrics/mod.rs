//! Logical pixel metrics and spacing scale before `UiScale` (Penpot `01 Tokens`).

#[cfg(test)]
mod tests;

/// Base design width in logical pixels.
pub const BASE_WIDTH: f32 = 1280.0;
/// Base design height in logical pixels.
pub const BASE_HEIGHT: f32 = 720.0;
/// Spacing scale (`4, 8, 12, 16, 24, 32, 48, 64`).
pub const SPACE: [f32; 8] = [4.0, 8.0, 12.0, 16.0, 24.0, 32.0, 48.0, 64.0];
/// Standard interactive button / row height.
pub const ROW: f32 = 48.0;
/// Menu button width.
pub const MENU_WIDTH: f32 = 320.0;
/// Standard control button width.
pub const CONTROL_WIDTH: f32 = 200.0;
/// Control corner radius.
pub const RADIUS: f32 = 6.0;
/// Panel / dialog corner radius.
pub const PANEL_RADIUS: f32 = 10.0;
/// Tile card corner radius.
pub const TILE_RADIUS: f32 = 5.0;
/// Human hand tile dimensions (width, height).
pub const TILE_HAND: (f32, f32) = (52.0, 72.0);
/// Discard river tile dimensions (width, height).
pub const TILE_RIVER: (f32, f32) = (34.0, 46.0);
/// Dora indicator / meld tile dimensions (width, height).
pub const TILE_DORA: (f32, f32) = (34.0, 46.0);
/// Seat card portrait / avatar slot size (square).
pub const AVATAR: f32 = 48.0;
/// Framed Live2D / character portrait stage dimensions for Left/Right side seats.
pub const CHARACTER_STAGE: (f32, f32) = (144.0, 180.0);
/// Framed Live2D / character portrait stage dimensions for the Human (bottom) seat.
pub const CHARACTER_STAGE_HUMAN: (f32, f32) = (152.0, 188.0);
/// Framed Live2D / character portrait stage dimensions for the Across (top) seat.
pub const CHARACTER_STAGE_ACROSS: (f32, f32) = (116.0, 140.0);

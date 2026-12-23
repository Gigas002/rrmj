//! rrmj's assets: the files a frontend reads when it starts, kept outside the program in an
//! `assets/` folder.
//!
//! ```text
//! assets/locales/<language>/*.ftl     the texts (Fluent)
//! assets/cheatsheet/<language>.toml   the rules cheatsheet
//! assets/media/...                    GUI media (SVG tiles, seat emblems, fonts)
//! assets/packs/<name>/...             optional GUI asset packs
//! ```
//!
//! [`Assets`] finds the folder and reads from it; every error names the file. [`check`]
//! reads all of it as a game would, and [`ship`] writes the checked files to a new folder:
//! the tool `rrmj-assets` is these two on a command line (feature `tool`).
//!
//! ```no_run
//! use rrmj_assets::Assets;
//!
//! // The folder the player named, or else `assets/` beside the program.
//! let assets = Assets::find(None)?;
//! rrmj_i18n::install(assets.texts("en")?);
//! # Ok::<(), rrmj_assets::Error>(())
//! ```

mod assets;
mod cheatsheet;
mod check;
mod error;
mod ship;

pub use assets::Assets;
pub use cheatsheet::{Cheatsheet, Part, Section, Tone, YakuRow};
pub use check::{LanguageReport, check};
pub use error::Error;
pub use ship::ship;

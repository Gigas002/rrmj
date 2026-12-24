//! Standalone Traditional Riichi Parlour menu and SVG tile-showcase preview.

use std::process::ExitCode;

fn main() -> ExitCode {
    match rrmj_bevy::preview() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(err.exit_code())
        }
    }
}

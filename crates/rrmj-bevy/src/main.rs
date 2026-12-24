//! Slim entry point for `rrmj-bevy` (docs/ARCHITECTURE.md §1.2).

use std::process::ExitCode;

fn main() -> ExitCode {
    match rrmj_bevy::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(err.exit_code())
        }
    }
}

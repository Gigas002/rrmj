//! `rrmj-assets`: checks an assets folder, and writes the one a release ships. The work is
//! the library's; this is its command line.

mod cli;

use std::io::{self, Write};
use std::process::ExitCode;

use clap::Parser;
use rrmj_assets::{Assets, Error, LanguageReport, check, ship};

use crate::cli::{Cli, Command};

fn main() -> ExitCode {
    match run(&Cli::parse().command) {
        Ok(reports) => match print(&reports, &mut io::stdout().lock()) {
            // A closed pipe (`| head`) is not an error.
            Err(err) if err.kind() != io::ErrorKind::BrokenPipe => {
                eprintln!("error: cannot write the report: {err}");
                ExitCode::FAILURE
            }
            _ => ExitCode::SUCCESS,
        },
        Err(errors) => {
            for err in errors {
                eprintln!("error: {err}");
            }
            ExitCode::FAILURE
        }
    }
}

fn run(command: &Command) -> Result<Vec<LanguageReport>, Vec<Error>> {
    let open = |dir| Assets::open(dir).map_err(|err| vec![err]);
    match command {
        Command::Check { assets } => check(&open(assets)?),
        Command::Build { assets, out } => ship(&open(assets)?, out),
    }
}

/// One line per language: `de: 180 of 214 texts, not translated: action-chi, ...`.
fn print(reports: &[LanguageReport], out: &mut impl Write) -> io::Result<()> {
    for report in reports {
        let missing = &report.untranslated;
        let all = report.texts + missing.len();
        write!(out, "{}: {} of {all} texts", report.language, report.texts)?;
        if !missing.is_empty() {
            write!(out, ", not translated: {}", missing.join(", "))?;
        }
        if !report.cheatsheet {
            write!(out, ", cheatsheet in English")?;
        }
        writeln!(out)?;
    }
    Ok(())
}

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use crate::arc_args::ARCArgs;
use crate::winapi::ARC;
use clap::Parser;
use std::fmt::Write as _;
use std::io::Error;
use std::process::{Command, ExitCode};

mod arc_args;
mod output;
mod winapi;

/// Exit code clap uses for a usage error, mirrored here since we render the
/// error ourselves instead of letting clap exit the process.
const USAGE_ERROR: u8 = 2;

fn main() -> ExitCode {
    // `try_parse` rather than `parse`: clap writes help and usage errors straight
    // to stdio and then exits, which is invisible without a console.
    let args = match ARCArgs::try_parse() {
        Ok(args) => args,
        Err(err) => {
            let text = err.render().to_string();
            return if err.use_stderr() {
                output::error(&text);
                ExitCode::from(USAGE_ERROR)
            } else {
                // --help and --version are successful output, not failures.
                output::info(&text);
                ExitCode::SUCCESS
            };
        }
    };

    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            output::error(&err.to_string());
            ExitCode::FAILURE
        }
    }
}

fn run(args: ARCArgs) -> Result<(), Error> {
    if args.list_displays {
        let settings = ARC::get_display_settings()?;
        let text = if args.json {
            serde_json::to_string_pretty(&settings)?
        } else {
            // HashMap order is unspecified; sort so the listing is stable.
            let mut ids: Vec<u8> = settings.keys().copied().collect();
            ids.sort_unstable();

            let mut text = String::from("Display settings:");
            for id in ids {
                let res = &settings[&id];
                let _ = write!(text, "\n{} - {}x{}", id, res.width, res.height);
            }
            text
        };
        output::info(&text);
        return Ok(());
    }

    // clap enforces these via `required_unless_present_any`, but reaching for a
    // message instead of `expect` keeps the failure visible: release builds are
    // `panic = "abort"`, so a panic here would exit with nothing shown at all.
    let (Some(width), Some(height)) = (args.width, args.height) else {
        return Err(Error::other("Both --width and --height must be provided"));
    };
    let Some(command) = args.command else {
        return Err(Error::other("No command was provided"));
    };

    let start_resolution = ARC::get_display_setting(args.display)?;
    ARC::set_resolution(args.display, width, height)?;
    let status = Command::new(&command)
        .spawn()
        .map_err(|e| Error::new(e.kind(), format!("Failed to start '{command}': {e}")))
        .and_then(|mut child| child.wait());

    // Restore first, then surface any launch failure: leaving the user on the
    // game's resolution while a dialog waits for them is the worse outcome.
    let restore = ARC::set_resolution(args.display, start_resolution.width, start_resolution.height);

    status?;
    restore?;

    Ok(())
}

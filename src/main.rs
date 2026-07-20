#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use crate::arc_args::ARCArgs;
use crate::winapi::ARC;
use clap::Parser;
use std::process::Command;

mod arc_args;
mod winapi;

fn main() -> Result<(), std::io::Error> {
    let args = ARCArgs::parse();

    if args.list_displays {
        let settings = ARC::get_display_settings()?;
        if args.json {
            println!("{}", serde_json::to_string_pretty(&settings)?);
        } else {
            println!("Display settings:");
            for (id, res) in settings {
                println!("{} - {}x{}", id, res.width, res.height);
            }
        }
        return Ok(());
    }
    let (width, height) = (
        args.width.expect("No width was provided"),
        args.height.expect("No height was provided"),
    );
    let start_resolution = ARC::get_display_setting(args.display)?;
    ARC::set_resolution(args.display, width, height)?;
    let mut cmd = Command::new(args.command.expect("No command was provided"));
    cmd.spawn()?.wait()?;
    ARC::set_resolution(
        args.display,
        start_resolution.width,
        start_resolution.height,
    )?;

    Ok(())
}

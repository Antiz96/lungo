//! Lungo - A simple systray applet to prevent the system from going idle or suspending on demand (including on laptop lid closure).

use clap::{CommandFactory, Parser};
use log::error;
use std::process;
use tokio::runtime;

mod args;
mod inhibit;
mod lockfile;
mod tray;

fn main() {
    // Parse arguments
    let args = args::Args::parse();

    // Generate shell completions if the `completion` subcommand is passed
    if let Some(args::Commands::Completion { shell }) = args.command {
        args::print_completions(shell, &mut args::Args::command());
        return;
    }

    // Generate the man page if the `manual` subcommand is passed
    if let Some(args::Commands::Manual) = args.command {
        args::print_manual().unwrap_or_else(|error| {
            eprintln!("Error: {error:?}");
            process::exit(99);
        });
        return;
    }

    // Initialize logger
    env_logger::init();

    // Create (if needed) and acquire lockfile
    // Exit if there's already an instance running
    // or if there was an issue creating or acquiring the lockfile (e.g. permission issue)
    let _lockfile = lockfile::acquire_lockfile().unwrap_or_else(|error| {
        error!("{error:?}");
        process::exit(3);
    });

    // Create multi-threaded tokio runtime
    let tokio_runtime = runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|error| {
            error!("Failed to create Tokio runtime: {error}");
            process::exit(4);
        });

    // Start the systray applet
    tokio_runtime.block_on(tray::run()).unwrap_or_else(|error| {
        error!("{error:?}");
        process::exit(5);
    });
}

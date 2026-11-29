//! Arguments definition and shell completion & man page generation

use anyhow::Context;
use clap::{Command, CommandFactory, Parser, Subcommand};
use clap_complete::{Generator, Shell, generate};
use clap_mangen::Man;
use clap_mangen::roff::{Roff, bold, roman};
use std::io;

// Arguments and help message
#[derive(Parser)]
#[command(
    author,
    version,
    about = "A simple systray applet to prevent the system from going idle or suspending on demand.",
    long_about = "A simple systray applet to prevent the system from going idle or suspending on demand (including on laptop lid closure).

Run `lungo` to start the systray applet.

Simply click on the systray applet to toggle it on and off.
The systray icon automatically changes to reflect the current state (\"moon cup\" when disabled, \"power cup\" when enabled).
The state can also be consulted and toggled from the systray applet menu.",
    after_help = "For more information, see the lungo(1) man page.",
    help_template = "{about}

{usage-heading} {usage}

{all-args} {after-help}"
)]
pub struct Args {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

// Subcommands
#[derive(Subcommand)]
pub enum Commands {
    #[command(about = "Generate shell completion for the specified shell")]
    Completion {
        #[arg(value_enum)]
        shell: Shell,
    },

    #[command(about = "Generate the man page")]
    Manual,
}

// Print shell completions
pub fn print_completions<G: Generator>(generator: G, cmd: &mut Command) {
    generate(
        generator,
        cmd,
        cmd.get_name().to_string(),
        &mut io::stdout(),
    );
}

// Print man page with customized sections ordering and content
pub fn print_manual() -> anyhow::Result<()> {
    let man = Man::new(Args::command())
        .title("lungo")
        .section("1")
        .date(r"\&") // Empty place holder for the date, it doesn't bring much value and may be a source of non-determinism
        .manual("Lungo Manual");
    let mut roff = Roff::default();
    let mut stdout = io::stdout();

    // Title section
    man.render_title(&mut stdout)
        .context("Failed to render man page title")?;

    // Name section
    man.render_name_section(&mut stdout)
        .context("Failed to render man page name section")?;

    // Description section
    // By default (and according to the man page convention), this section is after the synopsis section
    //
    // But I personally think it makes more sense to have the synopsis section right before the
    // options section (as the synopsis section refers to the existing options)
    man.render_description_section(&mut stdout)
        .context("Failed to render man page description section")?;

    // Synopsis section
    man.render_synopsis_section(&mut stdout)
        .context("Failed to render man page synopsis section")?;

    // Options section
    man.render_options_section(&mut stdout)
        .context("Failed to render man page options section")?;

    // Subcommands section
    // Manually re-written because the default renderer references subcommands as separate man pages
    // (e.g. "cmd-subcommand(1)"), while those man pages do not exist for this project
    //
    // Iterate through each subcommand and reformat its name as "cmd subcommand" instead
    roff.control("SH", ["SUBCOMMANDS"]);
    for sub in Args::command()
        .get_subcommands()
        .filter(|sub| !sub.is_hide_set())
    {
        roff.control("TP", []);
        roff.text([bold(format!("lungo {}", sub.get_name()))]);

        if let Some(about) = sub.get_about().or_else(|| sub.get_long_about()) {
            roff.text([roman(about.to_string())]);
        }
    }
    roff.control("TP", []); // The built-in help subcommand is hidden by default, so we manually write it
    roff.text([bold("lungo help")]);
    roff.text([roman(
        "Print the general help message or the help of the given subcommand(s)",
    )]);
    roff.to_writer(&mut stdout)
        .context("Failed to render man page subcommands section")?;
    roff = Roff::default();

    // Exit status section
    // Manually written because it does not exist in the `clap_mangen` "Man" impl
    roff.control("SH", ["EXIT STATUS"]);
    for (code, description) in [
        ("0", "OK"),
        ("3", "Failed to create or acquire the lockfile"),
        ("4", "Failed to create the tokio runtime"),
        ("5", "Failed to start the systray applet"),
        ("99", "Failed to generate the man page"),
    ] {
        roff.control("TP", []);
        roff.text([bold(code)]);
        roff.text([roman(description)]);
    }
    roff.to_writer(&mut stdout)
        .context("Failed to render man page exit status section")?;
    roff = Roff::default();

    // Bugs section
    // Manually written because it does not exist in the `clap_mangen` "Man" impl
    roff.control("SH", ["BUGS"]);
    roff.text([roman(
        "Please report bugs at <https://github.com/Antiz96/lungo/issues>",
    )]);
    roff.to_writer(&mut stdout)
        .context("Failed to render man page bugs section")?;

    // Authors section
    man.render_authors_section(&mut stdout)
        .context("Failed to render man page authors section")?;

    Ok(())
}

//! Arguments definition

use clap::Parser;

#[derive(Parser)]
#[command(
    version,
    about = "A simple systray applet to prevent the system from going idle or suspending on demand (including on laptop lid closure).",
    before_help = "Run `lungo` to start the systray applet.

Simply click on the systray applet to toggle it on and off.
The systray icon automatically changes to reflect the current state (\"moon cup\" when disabled, \"power cup\" when enabled).
The state can also be consulted and toggled from the systray applet menu.",
    after_help = "For more information, see the lungo(1) man page.",
    help_template = "{about}

{before-help} {all-args} {after-help}"
)]
pub struct Args {}

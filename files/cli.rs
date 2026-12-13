//! Minimal command-line interface for the Analog Obsession Brit 4K helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Analog Obsession Brit 4K v4.1.24 - Windows helper\n\
     \n\
     USAGE:\n\
         analog-obsession-brit-4k-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Analog Obsession Brit 4K\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Analog Obsession Brit 4K and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}

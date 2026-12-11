//! Minimal command-line interface for the Chaos Vray 6 For 3Ds Max helper binary.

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
    "Chaos Vray 6 For 3Ds Max v1.5.22 - Windows helper\n\
     \n\
     USAGE:\n\
         chaos-vray-6-for-3ds-max-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Chaos Vray 6 For 3Ds Max\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Chaos Vray 6 For 3Ds Max and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}

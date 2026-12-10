//! Minimal command-line interface for the Devart Dbforge Studio Sql Server 7 helper binary.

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
    "Devart Dbforge Studio Sql Server 7 v1.4.4 - Windows helper\n\
     \n\
     USAGE:\n\
         devart-dbforge-studio-sql-server-7-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Devart Dbforge Studio Sql Server 7\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Devart Dbforge Studio Sql Server 7 and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}

use std::io::Result;

use cargo_upgrade_command::{show_outdated_packages, update_all_packages_with, Installer};

fn main() -> Result<()> {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let flag = args.iter().position(|arg| arg == "--binstall");
    let installer = flag.map_or(Installer::Cargo, |index| {
        args.remove(index);
        Installer::Binstall
    });

    // Cargo passes "upgrade" before any user-supplied arguments.
    let cmd = match args.as_slice() {
        [cmd] => cmd.as_str(),
        [plugin, cmd] if plugin == "upgrade" => cmd.as_str(),
        [] if installer == Installer::Binstall => "upgrade",
        _ => "help",
    };
    match cmd.trim_start_matches('-') {
        "update" | "upgrade" | "u" => update_all_packages_with(installer),
        "outdated" | "list" | "show" | "o" | "l" => show_outdated_packages(),
        "version" | "v" => {
            print_version();
            Ok(())
        }
        _ => {
            print_help();
            Ok(())
        }
    }
}

fn print_version() {
    println!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

fn print_help() {
    print_version();
    println!("Usage: cargo upgrade [command] [--binstall]");
    println!("Commands:");
    println!("  -h, --help\t\t\tPrint this help message");
    println!("  -u, --update, --upgrade\tUpdate all outdated crates");
    println!("      --binstall\t\tUse cargo binstall for upgrades");
    println!("  -o, --outdated, --list\tShow all outdated crates");
    println!("  -v, --version\t\t\tPrint the version");
}

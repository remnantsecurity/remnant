mod archive;
mod commands;
mod output;
mod package_json;
mod policy;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(name = "remnant", version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Inspect {
        #[arg(long)]
        json: bool,
        path: PathBuf,
    },
    Install {
        #[arg(long)]
        dry_run: bool,
        #[arg(value_parser = parse_package_spec)]
        package_specs: Vec<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Inspect { json, path } => run_inspect(json, path),
        Commands::Install {
            dry_run,
            package_specs,
        } => run_install(dry_run, package_specs),
    }
}

fn parse_package_spec(argument: &str) -> Result<String, String> {
    if argument.starts_with('-') {
        Err(String::from(
            "unsupported install option; only documented Remnant options are accepted",
        ))
    } else {
        Ok(argument.to_owned())
    }
}

fn run_inspect(json: bool, path: PathBuf) {
    let output_format = if json {
        commands::inspect::InspectOutputFormat::Json
    } else {
        commands::inspect::InspectOutputFormat::Human
    };

    match commands::inspect::run(path, output_format) {
        Ok(outcome) => {
            let exit_code = outcome.exit_code();

            if exit_code != 0 {
                process::exit(exit_code);
            }
        }
        Err(error) => {
            let exit_code = error.exit_code();

            if !json {
                for line in commands::inspect::format_error_summary(&error) {
                    eprintln!("{line}");
                }
            }

            process::exit(exit_code);
        }
    }
}

fn run_install(dry_run: bool, package_specs: Vec<String>) {
    match commands::install::run(dry_run, package_specs) {
        Ok(outcome) => {
            let exit_code = outcome.exit_code();

            if exit_code != 0 {
                process::exit(exit_code);
            }
        }
        Err(error) => {
            for line in commands::install::format_error_summary(&error) {
                eprintln!("{line}");
            }

            process::exit(error.exit_code());
        }
    }
}

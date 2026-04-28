use clap::{Parser, Subcommand};
use std::fs;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "boustro")]
#[command(about = "Deterministic coverage-path planning for room cleaning routes")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Analyze a room JSON file and print a route card
    Analyze {
        /// Path to room JSON input
        file: String,
        /// Also print machine-readable JSON summary after the route card
        #[arg(long)]
        json: bool,
    },
    /// Print a complete sample room JSON document
    Sample,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command.unwrap_or(Commands::Sample) {
        Commands::Sample => {
            println!("{}", boustro::sample_room_json());
            ExitCode::SUCCESS
        }
        Commands::Analyze { file, json } => match run_analyze(&file, json) {
            Ok(output) => {
                println!("{output}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("boustro: {err}");
                ExitCode::from(1)
            }
        },
    }
}

fn run_analyze(file: &str, json: bool) -> Result<String, Box<dyn std::error::Error>> {
    let data = fs::read_to_string(file)?;
    let room = boustro::parse_room(&data)?;
    let report = boustro::plan_room(&room)?;
    let mut output = boustro::render_route_card(&report);
    if json {
        output.push_str("\nJSON summary:\n");
        output.push_str(&boustro::report_json(&report));
    }
    Ok(output)
}

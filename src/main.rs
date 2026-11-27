//! The `sovra-pi` command: `serve`, `call`, `pinout` and `--version`.

use std::io::Write as _;
use std::process::ExitCode;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use sovra_pi::boards::find_board;
use sovra_pi::system::Host;
use sovra_pi::{pinout, tools};

/// Raspberry Pi tools for Sovra and other MCP clients.
#[derive(Parser)]
#[command(name = "sovra-pi", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Serve every tool over MCP on stdin and stdout.
    Serve,
    /// Run one tool and print its result as JSON. Arguments are one JSON object or
    /// key=value pairs, for example `gpio_read gpio=17`.
    Call { tool: String, args: Vec<String> },
    /// Print a board's pin map, for example `sovra-pi pinout pi 5 --svg`. Without a
    /// board, this Pi's own.
    Pinout {
        board: Vec<String>,
        /// Print the drawing as SVG instead of a table.
        #[arg(long)]
        svg: bool,
        /// One connector, when the board has several (j8, p1-rev1, p1-rev2, p5, pico).
        #[arg(long)]
        map: Option<String>,
    },
}

fn print(text: &str) -> ExitCode {
    let mut stdout = std::io::stdout().lock();
    if writeln!(stdout, "{text}").is_err() {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn fail(text: &str) -> ExitCode {
    let _ = writeln!(std::io::stderr(), "sovra-pi: {text}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Serve => {
            tracing_subscriber::fmt()
                .with_writer(std::io::stderr)
                .with_env_filter(
                    tracing_subscriber::EnvFilter::try_from_default_env()
                        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
                )
                .with_ansi(false)
                .init();
            match sovra_pi::server::serve(Arc::new(Host)) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => fail(&error.to_string()),
            }
        }
        Command::Call { tool, args } => {
            let args = match tools::args_from_cli(&args) {
                Ok(args) => args,
                Err(error) => return fail(&error),
            };
            let outcome = tools::call(&Host, &tool, &args);
            let ok = outcome.is_ok();
            let value = tools::envelope(&tool, &outcome);
            let text = serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string());
            match (print(&text), ok) {
                (code, true) => code,
                (_, false) => ExitCode::FAILURE,
            }
        }
        Command::Pinout { board, svg, map } => {
            let words = board.join(" ");
            let board = if words.trim().is_empty() {
                match tools::pinout::board_for(&Host, None) {
                    Ok(board) => board,
                    Err(failed) => return fail(&failed.message),
                }
            } else {
                match find_board(&words) {
                    Some(board) => board,
                    None => {
                        return fail(&format!(
                            "I don't know a board called \"{words}\". Try \"pi 5\", \"pi 4\", \"zero 2\" or \"pico w\"."
                        ));
                    }
                }
            };
            if !svg {
                return print(&board.gpio_guide());
            }
            let maps = board.pin_maps();
            let chosen = match &map {
                Some(id) => maps.iter().find(|candidate| candidate.id == id),
                None => maps.first(),
            };
            match chosen {
                Some(chosen) => print(&pinout::board_svg(board, chosen)),
                None if maps.is_empty() => fail(board.gpio_note()),
                None => fail(&format!(
                    "The {} has no {} connector.",
                    board.name,
                    map.unwrap_or_default()
                )),
            }
        }
    }
}

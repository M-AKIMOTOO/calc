mod cli;
mod detail;
mod eval;
mod output;

use std::env;
use std::fs;
use std::io::{self, Read};

use cli::{Action, HELP, InputMode, parse_args};
use detail::print_detail;
use eval::{PreparedExpr, evaluate_scalar, evaluate_stream};
use output::{Stats, format_value, parse_number_format};

fn main() {
    if let Err(error) = run() {
        if error == HELP {
            print!("{HELP}");
            return;
        }
        eprintln!("error: {error}");
        if should_print_shell_quote_note(&error) {
            eprintln!(
                "note: use single quotes, not double quotes, for $1-style expressions in the shell."
            );
        }
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let action = parse_args(env::args().skip(1))?;
    let Action::Run(config) = action else {
        if action == Action::Detail {
            print_detail();
            return Ok(());
        }
        return Err(HELP.to_string());
    };
    let prepared = PreparedExpr::new(&config.expression)?;
    let number_format = parse_number_format(config.format.as_deref(), config.precision)?;

    match config.input {
        InputMode::EvalOnly => {
            let value = evaluate_scalar(&prepared)?;
            if config.stats {
                print_stats(single_stats(value), number_format);
            } else {
                println!("{}", format_value(value, number_format));
            }
        }
        InputMode::File(path) => {
            let data = fs::read_to_string(&path)
                .map_err(|error| format!("failed to read {path}: {error}"))?;
            let mut stats = Stats::new();
            evaluate_stream(
                &prepared,
                &data,
                config.delimiter.as_deref(),
                &config.comment_markers,
                |value| {
                    stats.push(value);
                    if !config.stats {
                        println!("{}", format_value(value, number_format));
                    }
                },
            )?;
            if config.stats {
                if stats.count() == 0 {
                    return Err("no results for --stats".to_string());
                }
                print_stats(stats, number_format);
            }
        }
        InputMode::Stdin => {
            let data = read_stdin()?;
            let mut stats = Stats::new();
            evaluate_stream(
                &prepared,
                &data,
                config.delimiter.as_deref(),
                &config.comment_markers,
                |value| {
                    stats.push(value);
                    if !config.stats {
                        println!("{}", format_value(value, number_format));
                    }
                },
            )?;
            if config.stats {
                if stats.count() == 0 {
                    return Err("no results for --stats".to_string());
                }
                print_stats(stats, number_format);
            }
        }
    }

    Ok(())
}

fn read_stdin() -> Result<String, String> {
    let mut data = String::new();
    io::stdin()
        .lock()
        .read_to_string(&mut data)
        .map_err(|error| format!("failed to read stdin: {error}"))?;
    Ok(data)
}

fn should_print_shell_quote_note(error: &str) -> bool {
    error.starts_with("invalid expression:")
        || error.contains("invalid column reference")
        || error.starts_with("column references are 1-based")
        || error.starts_with("failed to evaluate")
}

fn single_stats(value: f64) -> Stats {
    let mut stats = Stats::new();
    stats.push(value);
    stats
}

fn print_stats(stats: Stats, number_format: output::NumberFormat) {
    println!("count: {}", stats.count());
    println!("sum: {}", format_value(stats.sum(), number_format));
    println!("mean: {}", format_value(stats.mean(), number_format));
    println!("min: {}", format_value(stats.min(), number_format));
    println!("max: {}", format_value(stats.max(), number_format));
}

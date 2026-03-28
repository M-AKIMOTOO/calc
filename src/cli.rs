use std::io::{self, IsTerminal};

pub(crate) const HELP: &str = "\
calc - evaluate expressions and column formulas

Usage:
  calc --detail
  calc --eq EXPR
  calc EXPR [FILE]
  cat data.txt | calc EXPR

Options:
  --detail           Show the full README-based guide
  --eq EXPR          Evaluate a single expression and print the result
  --stats            Print count, sum, mean, min, and max of the results
  --format FMT       Output format: plain, fixed, scientific, %.3f, %.3e, ...
  --precision N      Digits after the decimal point for fixed/scientific output
  --delimiter TXT    Split input on this delimiter instead of whitespace
  --comments MARK... Ignore lines containing these markers (default: #)
  -h, --help         Show this help

Built-in functions:
  log ln log10 log2 exp sqrt abs sin cos tan asin acos atan atan2
  sinh cosh tanh asinh acosh atanh floor ceil round signum
  pow hypot sum mean min max

Notes:
  Use single quotes, not double quotes, for $1-style expressions in the shell.
  Use --detail for the full README-based guide.
";

const LONG_OPTIONS: &[&str] = &[
    "--help",
    "--detail",
    "--eq",
    "--stats",
    "--format",
    "--precision",
    "--delimiter",
    "--comments",
];

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Config {
    pub(crate) expression: String,
    pub(crate) input: InputMode,
    pub(crate) stats: bool,
    pub(crate) format: Option<String>,
    pub(crate) precision: Option<usize>,
    pub(crate) delimiter: Option<String>,
    pub(crate) comment_markers: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum InputMode {
    EvalOnly,
    File(String),
    Stdin,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Detail,
    Run(Config),
}

pub(crate) fn parse_args<I>(args: I) -> Result<Action, String>
where
    I: IntoIterator<Item = String>,
{
    let args: Vec<String> = args.into_iter().collect();
    if args.is_empty() {
        return Err(HELP.to_string());
    }

    let mut delimiter = None;
    let mut comment_markers = vec!["#".to_string()];
    let mut stats = false;
    let mut format = None;
    let mut precision = None;
    let mut eval_expr = None;
    let mut positional = Vec::new();

    let mut i = 0usize;
    while i < args.len() {
        let option = resolve_long_option(&args[i])?;
        match option.as_str() {
            "-h" | "--help" => return Err(HELP.to_string()),
            "--detail" => return Ok(Action::Detail),
            "--eq" => {
                i += 1;
                let expr = args
                    .get(i)
                    .ok_or_else(|| "missing value for --eq".to_string())?;
                eval_expr = Some(expr.clone());
            }
            "--stats" => {
                stats = true;
            }
            "--format" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| "missing value for --format".to_string())?;
                format = Some(value.clone());
            }
            "--precision" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| "missing value for --precision".to_string())?;
                precision = Some(
                    value
                        .parse::<usize>()
                        .map_err(|_| format!("invalid value for --precision: {value}"))?,
                );
            }
            "--delimiter" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| "missing value for --delimiter".to_string())?;
                if value.is_empty() {
                    return Err("empty value for --delimiter".to_string());
                }
                delimiter = Some(value.clone());
            }
            "--comments" => {
                let mut consumed = 0usize;
                let mut markers = Vec::new();
                while let Some(value) = args.get(i + 1 + consumed) {
                    if value.starts_with('-') {
                        break;
                    }
                    let remaining = &args[i + 1 + consumed..];
                    if remaining.len() == 1 {
                        break;
                    }
                    if remaining.len() == 2 && looks_like_expression(&remaining[0]) {
                        break;
                    }
                    markers.push(value.clone());
                    consumed += 1;
                }
                if consumed == 0 {
                    return Err("missing marker for --comments".to_string());
                }
                comment_markers = markers;
                i += consumed;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown option: {other}\n\n{HELP}"));
            }
            _ => positional.push(args[i].clone()),
        }
        i += 1;
    }

    if let Some(expression) = eval_expr {
        if !positional.is_empty() {
            return Err(format!(
                "unexpected extra argument: {}\n\n{HELP}",
                positional[0]
            ));
        }
        return Ok(Action::Run(Config {
            expression,
            input: InputMode::EvalOnly,
            stats,
            format,
            precision,
            delimiter,
            comment_markers,
        }));
    }

    let expression = positional
        .first()
        .cloned()
        .ok_or_else(|| format!("missing expression\n\n{HELP}"))?;
    let input = if let Some(path) = positional.get(1) {
        InputMode::File(path.clone())
    } else if io::stdin().is_terminal() {
        return Err(format!("missing input file or stdin\n\n{HELP}"));
    } else {
        InputMode::Stdin
    };
    if positional.len() > 2 {
        return Err(format!(
            "unexpected extra argument: {}\n\n{HELP}",
            positional[2]
        ));
    }

    Ok(Action::Run(Config {
        expression,
        input,
        stats,
        format,
        precision,
        delimiter,
        comment_markers,
    }))
}

fn looks_like_expression(value: &str) -> bool {
    value.contains('$')
        || value.parse::<f64>().is_ok()
        || value.contains(['+', '-', '*', '/', '^', '(', ')', ','])
        || value.chars().any(|ch| ch.is_ascii_alphabetic())
}

fn resolve_long_option(option: &str) -> Result<String, String> {
    if !option.starts_with("--") {
        return Ok(option.to_string());
    }
    if LONG_OPTIONS.contains(&option) {
        return Ok(option.to_string());
    }

    let matches: Vec<&str> = LONG_OPTIONS
        .iter()
        .copied()
        .filter(|candidate| candidate.starts_with(option))
        .collect();
    match matches.len() {
        0 => Ok(option.to_string()),
        1 => Ok(matches[0].to_string()),
        _ => Err(format!(
            "ambiguous option: {option} (could be {})\n\n{HELP}",
            matches.join(", ")
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_args_supports_eq() {
        let config = parse_args(["--eq".to_string(), "10 + 10".to_string()]).unwrap();
        assert_eq!(
            config,
            Action::Run(Config {
                expression: "10 + 10".to_string(),
                input: InputMode::EvalOnly,
                stats: false,
                format: None,
                precision: None,
                delimiter: None,
                comment_markers: vec!["#".to_string()],
            })
        );
    }

    #[test]
    fn parse_args_accepts_multiple_comment_markers() {
        let config = parse_args([
            "--comments".to_string(),
            "#".to_string(),
            "!".to_string(),
            "%".to_string(),
            "$1 + $2".to_string(),
            "data.txt".to_string(),
        ])
        .unwrap();

        let Action::Run(config) = config else {
            panic!("expected run config");
        };
        assert_eq!(config.comment_markers, vec!["#", "!", "%"]);
    }

    #[test]
    fn parse_args_keeps_expression_and_file_after_comments() {
        let config = parse_args([
            "--comments".to_string(),
            "#".to_string(),
            "!".to_string(),
            "$1 + $2".to_string(),
            "data.txt".to_string(),
        ])
        .unwrap();

        let Action::Run(config) = config else {
            panic!("expected run config");
        };
        assert_eq!(config.expression, "$1 + $2");
        assert_eq!(config.input, InputMode::File("data.txt".to_string()));
        assert_eq!(config.comment_markers, vec!["#", "!"]);
    }

    #[test]
    fn parse_args_supports_detail() {
        let action = parse_args(["--detail".to_string()]).unwrap();
        assert_eq!(action, Action::Detail);
    }

    #[test]
    fn parse_args_supports_output_options() {
        let action = parse_args([
            "--stats".to_string(),
            "--format".to_string(),
            "%.3e".to_string(),
            "--precision".to_string(),
            "4".to_string(),
            "$1+$2".to_string(),
            "data.txt".to_string(),
        ])
        .unwrap();
        let Action::Run(config) = action else {
            panic!("expected run config");
        };
        assert!(config.stats);
        assert_eq!(config.format, Some("%.3e".to_string()));
        assert_eq!(config.precision, Some(4));
    }

    #[test]
    fn parse_args_accepts_unique_long_option_prefixes() {
        let action = parse_args([
            "--prec".to_string(),
            "4".to_string(),
            "--deli".to_string(),
            ",".to_string(),
            "$1+$2".to_string(),
            "data.csv".to_string(),
        ])
        .unwrap();
        let Action::Run(config) = action else {
            panic!("expected run config");
        };
        assert_eq!(config.precision, Some(4));
        assert_eq!(config.delimiter, Some(",".to_string()));
    }

    #[test]
    fn parse_args_reports_ambiguous_long_option_prefix() {
        let error = parse_args(["--de".to_string()]).unwrap_err();
        assert!(error.contains("ambiguous option: --de"));
        assert!(error.contains("--detail"));
        assert!(error.contains("--delimiter"));
    }
}

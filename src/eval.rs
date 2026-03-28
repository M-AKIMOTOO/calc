use meval::{Context, Expr};

pub(crate) struct PreparedExpr {
    original: String,
    compiled: Expr,
    columns: Vec<ColumnBinding>,
}

struct ColumnBinding {
    index: usize,
    variable: &'static str,
}

impl PreparedExpr {
    pub(crate) fn new(expression: &str) -> Result<Self, String> {
        let (rewritten, columns) = rewrite_expression(expression)?;
        let compiled = rewritten
            .parse::<Expr>()
            .map_err(|error| format!("invalid expression: {error}"))?;
        Ok(Self {
            original: expression.to_string(),
            compiled,
            columns,
        })
    }
}

pub(crate) fn evaluate_scalar(expr: &PreparedExpr) -> Result<f64, String> {
    let context = default_context();
    expr.compiled
        .eval_with_context(context)
        .map_err(|error| format!("failed to evaluate '{}': {error}", expr.original))
}

pub(crate) fn evaluate_stream(
    expr: &PreparedExpr,
    data: &str,
    delimiter: Option<&str>,
    comment_markers: &[String],
    mut emit: impl FnMut(f64),
) -> Result<(), String> {
    for (line_no, raw) in data.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || is_comment_line(line, comment_markers) {
            continue;
        }
        let columns = split_columns(line, delimiter);
        let value = evaluate_line(expr, &columns, line_no + 1)?;
        emit(value);
    }
    Ok(())
}

pub(crate) fn split_columns<'a>(line: &'a str, delimiter: Option<&str>) -> Vec<&'a str> {
    match delimiter {
        Some(delimiter) => line.split(delimiter).map(str::trim).collect(),
        None => line.split_whitespace().collect(),
    }
}

pub(crate) fn is_comment_line(line: &str, comment_markers: &[String]) -> bool {
    comment_markers.iter().any(|marker| line.contains(marker))
}

fn evaluate_line(expr: &PreparedExpr, columns: &[&str], line_no: usize) -> Result<f64, String> {
    let mut context = default_context();
    for binding in &expr.columns {
        let value = columns.get(binding.index - 1).ok_or_else(|| {
            format!(
                "line {line_no} does not have column {} for expression '{}'",
                binding.index, expr.original
            )
        })?;
        let parsed = value.parse::<f64>().map_err(|_| {
            format!(
                "line {line_no} column {} is not numeric: {value}",
                binding.index
            )
        })?;
        context.var(binding.variable, parsed);
    }

    expr.compiled.eval_with_context(context).map_err(|error| {
        format!(
            "failed to evaluate '{}' on line {line_no}: {error}",
            expr.original
        )
    })
}

fn default_context() -> Context<'static> {
    let mut context = Context::new();
    context.var("pi", std::f64::consts::PI);
    context.var("e", std::f64::consts::E);
    context.func("log", f64::ln);
    context.func("log10", f64::log10);
    context.func("log2", f64::log2);
    context.func2("pow", f64::powf);
    context.func2("hypot", f64::hypot);
    context.funcn("sum", sum_array, 1..);
    context.funcn("mean", mean_array, 1..);
    context
}

fn sum_array(args: &[f64]) -> f64 {
    args.iter().sum()
}

fn mean_array(args: &[f64]) -> f64 {
    sum_array(args) / args.len() as f64
}

fn rewrite_expression(expression: &str) -> Result<(String, Vec<ColumnBinding>), String> {
    let chars: Vec<char> = expression.chars().collect();
    let mut output = String::with_capacity(expression.len());
    let mut columns = Vec::new();
    let mut i = 0usize;

    while i < chars.len() {
        if chars[i] != '$' {
            output.push(chars[i]);
            i += 1;
            continue;
        }

        let start = i + 1;
        let mut end = start;
        while end < chars.len() && chars[end].is_ascii_digit() {
            end += 1;
        }
        if end == start {
            return Err(format!(
                "invalid column reference near '$' in '{expression}'"
            ));
        }

        let number: usize = chars[start..end]
            .iter()
            .collect::<String>()
            .parse()
            .map_err(|_| format!("invalid column reference in '{expression}'"))?;
        if number == 0 {
            return Err("column references are 1-based".to_string());
        }

        let variable = column_name(number);
        if !columns
            .iter()
            .any(|binding: &ColumnBinding| binding.index == number)
        {
            columns.push(ColumnBinding {
                index: number,
                variable,
            });
        }
        output.push_str(variable);
        i = end;
    }

    Ok((output, columns))
}

fn column_name(index: usize) -> &'static str {
    Box::leak(format!("col_{index}").into_boxed_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrite_expression_replaces_column_references() {
        let expr = PreparedExpr::new("log($1) + $2 * $10").unwrap();
        let indexes: Vec<usize> = expr.columns.iter().map(|binding| binding.index).collect();
        assert_eq!(indexes, vec![1, 2, 10]);
    }

    #[test]
    fn scalar_eval_works() {
        let expr = PreparedExpr::new("10 + 10").unwrap();
        assert_eq!(evaluate_scalar(&expr).unwrap(), 20.0);
    }

    #[test]
    fn line_eval_works() {
        let expr = PreparedExpr::new("log($1) + log($2)").unwrap();
        let mut values = Vec::new();
        evaluate_stream(&expr, "10 100\n", None, &["#".to_string()], |value| {
            values.push(value)
        })
        .unwrap();
        let expected = 10.0_f64.ln() + 100.0_f64.ln();
        assert!((values[0] - expected).abs() < 1e-9);
    }

    #[test]
    fn custom_delimiter_split_works() {
        let fields = split_columns("1, 2,3", Some(","));
        assert_eq!(fields, vec!["1", "2", "3"]);
    }

    #[test]
    fn built_in_math_functions_work() {
        let expr = PreparedExpr::new(
            "exp(1) + sqrt(9) + sin(0) + cos(0) + tan(0) + atan(1) + atan2(1, 1) + pow(2, 3) + hypot(3, 4) + log10(1000) + log2(8) + sum(1, 2, 3) + mean(2, 4, 6)",
        )
        .unwrap();
        let value = evaluate_scalar(&expr).unwrap();
        let expected = std::f64::consts::E
            + 3.0
            + 0.0_f64.sin()
            + 0.0_f64.cos()
            + 0.0_f64.tan()
            + 1.0_f64.atan()
            + 1.0_f64.atan2(1.0)
            + 2.0_f64.powf(3.0)
            + 3.0_f64.hypot(4.0)
            + 1000.0_f64.log10()
            + 8.0_f64.log2()
            + 6.0
            + 4.0;
        assert!((value - expected).abs() < 1e-9);
    }

    #[test]
    fn comment_markers_skip_lines_containing_marker_anywhere() {
        let expr = PreparedExpr::new("$1 + $2").unwrap();
        let mut values = Vec::new();
        evaluate_stream(
            &expr,
            "1 2\n12 # 34\n3 4\n",
            None,
            &["#".to_string()],
            |value| values.push(value),
        )
        .unwrap();
        assert_eq!(values, vec![3.0, 7.0]);
    }
}

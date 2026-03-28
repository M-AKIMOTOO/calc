#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NumberFormat {
    Plain,
    Fixed(Option<usize>),
    ScientificLower(Option<usize>),
    ScientificUpper(Option<usize>),
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Stats {
    count: usize,
    sum: f64,
    min: f64,
    max: f64,
}

impl Stats {
    pub(crate) fn new() -> Self {
        Self {
            count: 0,
            sum: 0.0,
            min: 0.0,
            max: 0.0,
        }
    }

    pub(crate) fn push(&mut self, value: f64) {
        if self.count == 0 {
            self.min = value;
            self.max = value;
        } else {
            self.min = self.min.min(value);
            self.max = self.max.max(value);
        }
        self.count += 1;
        self.sum += value;
    }

    pub(crate) fn count(&self) -> usize {
        self.count
    }

    pub(crate) fn sum(&self) -> f64 {
        self.sum
    }

    pub(crate) fn mean(&self) -> f64 {
        self.sum / self.count as f64
    }

    pub(crate) fn min(&self) -> f64 {
        self.min
    }

    pub(crate) fn max(&self) -> f64 {
        self.max
    }
}

pub(crate) fn parse_number_format(
    format: Option<&str>,
    precision: Option<usize>,
) -> Result<NumberFormat, String> {
    let Some(format) = format else {
        return Ok(match precision {
            Some(precision) => NumberFormat::Fixed(Some(precision)),
            None => NumberFormat::Plain,
        });
    };

    match format {
        "plain" => Ok(NumberFormat::Plain),
        "fixed" | "f" => Ok(NumberFormat::Fixed(precision)),
        "scientific" | "e" => Ok(NumberFormat::ScientificLower(precision)),
        "scientific-upper" | "E" => Ok(NumberFormat::ScientificUpper(precision)),
        _ => parse_printf_like_format(format, precision),
    }
}

fn parse_printf_like_format(
    format: &str,
    fallback_precision: Option<usize>,
) -> Result<NumberFormat, String> {
    if !format.starts_with('%') {
        return Err(format!("invalid value for --format: {format}"));
    }

    let rest = &format[1..];
    if let Some(spec) = rest.strip_prefix('.') {
        let precision_end = spec
            .find(|ch: char| !ch.is_ascii_digit())
            .ok_or_else(|| format!("invalid value for --format: {format}"))?;
        let precision = spec[..precision_end]
            .parse::<usize>()
            .map_err(|_| format!("invalid value for --format: {format}"))?;
        let kind = spec[precision_end..]
            .chars()
            .next()
            .ok_or_else(|| format!("invalid value for --format: {format}"))?;
        return parse_kind(kind, Some(precision), format);
    }

    let kind = rest
        .chars()
        .next()
        .ok_or_else(|| format!("invalid value for --format: {format}"))?;
    parse_kind(kind, fallback_precision, format)
}

fn parse_kind(
    kind: char,
    precision: Option<usize>,
    original: &str,
) -> Result<NumberFormat, String> {
    match kind {
        'f' => Ok(NumberFormat::Fixed(precision)),
        'e' => Ok(NumberFormat::ScientificLower(precision)),
        'E' => Ok(NumberFormat::ScientificUpper(precision)),
        _ => Err(format!("invalid value for --format: {original}")),
    }
}

pub(crate) fn format_value(value: f64, format: NumberFormat) -> String {
    match format {
        NumberFormat::Plain => format!("{value}"),
        NumberFormat::Fixed(Some(precision)) => format!("{value:.precision$}"),
        NumberFormat::Fixed(None) => format!("{value}"),
        NumberFormat::ScientificLower(Some(precision)) => format!("{value:.precision$e}"),
        NumberFormat::ScientificLower(None) => format!("{value:e}"),
        NumberFormat::ScientificUpper(Some(precision)) => format!("{value:.precision$E}"),
        NumberFormat::ScientificUpper(None) => format!("{value:E}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precision_defaults_to_fixed() {
        assert_eq!(
            parse_number_format(None, Some(3)).unwrap(),
            NumberFormat::Fixed(Some(3))
        );
    }

    #[test]
    fn printf_like_formats_are_supported() {
        assert_eq!(
            parse_number_format(Some("%.3e"), None).unwrap(),
            NumberFormat::ScientificLower(Some(3))
        );
        assert_eq!(
            parse_number_format(Some("%f"), Some(2)).unwrap(),
            NumberFormat::Fixed(Some(2))
        );
    }

    #[test]
    fn stats_collect_values() {
        let mut stats = Stats::new();
        stats.push(1.0);
        stats.push(3.0);
        stats.push(5.0);
        assert_eq!(stats.count(), 3);
        assert_eq!(stats.sum(), 9.0);
        assert_eq!(stats.mean(), 3.0);
        assert_eq!(stats.min(), 1.0);
        assert_eq!(stats.max(), 5.0);
    }
}

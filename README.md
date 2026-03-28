# calc

`calc` is a lightweight CLI for evaluating expressions directly or row by row from text data.

It supports:

- single expressions such as `10 + 10`
- column-based formulas such as `log($1) + log($2)`
- whitespace-delimited input by default
- custom delimiters such as `,` for csv-like data
- comment-marker skipping similar to `tgplot`
- output formatting with `--format` and `--precision`
- summary statistics with `--stats`

## Quick Start

Evaluate one expression:

```bash
calc --eq '10 + 10'
```

Output:

```text
20
```

Evaluate a formula for each row in a file:

```bash
calc 'log($1) + log($2)' test.txt
```

If `test.txt` is:

```text
10 100
1 1
```

Output:

```text
6.907755278982138
0
```

Use a custom delimiter:

```bash
calc --delimiter ',' '$1 * $2' data.csv
```

If `data.csv` is:

```text
2,3
4,5
```

Output:

```text
6
20
```

Skip lines containing comment markers:

```bash
calc --comments '#' '$1 + $2' data.txt
```

If `data.txt` is:

```text
1 2
12 # 34
3 4
```

Output:

```text
3
7
```

Multiple comment markers are accepted:

```bash
calc --comments '#' '!' '%' '$1 + $2' data.txt
```

Print formatted values:

```bash
calc --precision 3 '$1 / $2' data.txt
calc --format scientific '$1 / $2' data.txt
calc --format '%.3e' '$1 / $2' data.txt
```

Print summary statistics instead of per-row values:

```bash
calc --stats '$1 + $2' data.txt
```

Output:

```text
count: 2
sum: 10
mean: 5
min: 3
max: 7
```

## Input Rules

- Column references are 1-based: `$1`, `$2`, `$3`, ...
- Input is split on whitespace by default.
- `--delimiter ','` switches to a custom delimiter.
- Fields are trimmed after splitting with a custom delimiter.
- Empty lines are ignored.
- `--comments` skips lines containing any specified marker anywhere in the line.
- `--precision N` uses fixed-point output with `N` digits after the decimal point.
- `--format` accepts `plain`, `fixed`, `scientific`, `scientific-upper`, and simple printf-like forms such as `%.3f`, `%.3e`, `%.3E`.
- `--stats` prints `count`, `sum`, `mean`, `min`, and `max` of the computed results.

## Shell Notes

Use single quotes, not double quotes, for `$1`-style expressions in the shell.

Correct:

```bash
calc '$2^2 + $3^2' a.txt
```

Wrong in most shells:

```bash
calc "$2^2 + $3^2" a.txt
```

Double quotes allow shell expansion of `$2` and `$3` before `calc` sees them.

## Built-in Functions

- `log`, `ln`
- `log10`, `log2`
- `exp`, `sqrt`, `abs`
- `sin`, `cos`, `tan`
- `asin`, `acos`, `atan`, `atan2`
- `sinh`, `cosh`, `tanh`
- `asinh`, `acosh`, `atanh`
- `floor`, `ceil`, `round`, `signum`
- `pow`, `hypot`
- `sum`, `mean`, `min`, `max`

## Usage

```bash
calc --eq EXPR
calc --stats EXPR [FILE]
calc EXPR [FILE]
cat data.txt | calc EXPR
```

## Detail

Run this to read the formatted manual in the terminal:

```bash
calc --detail
```

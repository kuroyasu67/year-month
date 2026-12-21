//! Procedural macros for the [year-month](https://crates.io/crates/year-month) crate.
//!
//! Do not depend on this crate directly.
//! Enable the `macros` feature of `year-month` and use the macros re-exported from it.

use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

/// The minimum year, which must equal `year_month::MIN_YEAR`.
const MIN_YEAR: i32 = 1;
/// The maximum year, which must equal `year_month::MAX_YEAR`.
const MAX_YEAR: i32 = 9999;
/// The number of months in a year.
const MONTHS_PER_YEAR: u8 = 12;
/// The number of digits of the year in the `YYYY-MM` notation.
const YEAR_DIGITS: usize = 4;
/// The number of digits of the month in the `YYYY-MM` notation.
const MONTH_DIGITS: usize = 2;

#[expect(
    missing_docs,
    reason = "documented at the re-export in the year-month crate"
)]
#[proc_macro]
pub fn year_month(input: TokenStream) -> TokenStream {
    match expand(input) {
        Ok(output) => output,
        Err((error, span)) => compile_error(error.message(), span),
    }
}

/// An error found while parsing the input of the macro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParseError {
    /// The input is not a year and a month joined by a hyphen.
    Format,
    /// The year is not four ASCII digits.
    YearFormat,
    /// The year is outside the range from [`MIN_YEAR`] to [`MAX_YEAR`].
    YearRange,
    /// The month is not two ASCII digits.
    MonthFormat,
    /// The month is outside the range from 1 to 12.
    MonthRange,
}

impl ParseError {
    /// Returns the message reported as a compile error.
    const fn message(self) -> &'static str {
        match self {
            Self::Format => "expected a year-month in the `YYYY-MM` format, such as `2026-12`",
            Self::YearFormat => "the year must be four ASCII digits",
            Self::YearRange => "the year must be between 0001 and 9999",
            Self::MonthFormat => "the month must be two ASCII digits",
            Self::MonthRange => "the month must be between 01 and 12",
        }
    }
}

/// Parses the input of the macro and generates the expression that creates the year-month.
///
/// On failure, returns the error and the span of the token that caused it.
fn expand(input: TokenStream) -> Result<TokenStream, (ParseError, Span)> {
    let tokens = flatten_none_groups(input);
    let [
        TokenTree::Literal(year),
        TokenTree::Punct(hyphen),
        TokenTree::Literal(month),
    ] = tokens.as_slice()
    else {
        return Err((ParseError::Format, Span::call_site()));
    };
    if hyphen.as_char() != '-' {
        return Err((ParseError::Format, hyphen.span()));
    }
    let year_value = parse_year(&year.to_string()).map_err(|e| (e, year.span()))?;
    let month_value = parse_month(&month.to_string()).map_err(|e| (e, month.span()))?;
    Ok(generate(year_value, month_value))
}

/// Collects the tokens of the input, expanding groups without delimiters.
///
/// A literal passed through a `macro_rules!` fragment such as `$year:literal` arrives wrapped
/// in a group without delimiters, so the group is expanded to accept such input.
fn flatten_none_groups(input: TokenStream) -> Vec<TokenTree> {
    let mut tokens = Vec::new();
    for token in input {
        match token {
            TokenTree::Group(group) if group.delimiter() == Delimiter::None => {
                tokens.extend(flatten_none_groups(group.stream()));
            }
            other => tokens.push(other),
        }
    }
    tokens
}

/// Parses a year consisting of exactly four ASCII digits.
fn parse_year(s: &str) -> Result<i32, ParseError> {
    let year: i32 = parse_fixed_digits(s, YEAR_DIGITS).ok_or(ParseError::YearFormat)?;
    if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
        return Err(ParseError::YearRange);
    }
    Ok(year)
}

/// Parses a month consisting of exactly two ASCII digits.
fn parse_month(s: &str) -> Result<u8, ParseError> {
    let month: u8 = parse_fixed_digits(s, MONTH_DIGITS).ok_or(ParseError::MonthFormat)?;
    if !(1..=MONTHS_PER_YEAR).contains(&month) {
        return Err(ParseError::MonthRange);
    }
    Ok(month)
}

/// Converts a string consisting only of the given number of ASCII digits to a number.
///
/// Returns `None` if the number of digits differs, or if the string contains a non-digit
/// character such as a sign, a suffix or a quotation mark.
fn parse_fixed_digits<T: std::str::FromStr>(s: &str, digits: usize) -> Option<T> {
    if s.len() != digits || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// Generates the expression that creates the year-month from a validated year and month.
fn generate(year: i32, month: u8) -> TokenStream {
    // 関数本体にあるインライン定数ブロックはcargo checkで評価されないため、const項目に格納する
    // 値はこのマクロで検証済みだが、__from_macroも範囲を検証し、不正な年月の構築を防ぐ
    let code = format!(
        "{{ const YEAR_MONTH: ::year_month::YearMonth = \
         ::year_month::YearMonth::__from_macro({year}, {month}); YEAR_MONTH }}"
    );
    // 固定の書式に数値だけを埋め込んだ文字列であり、常にトークン列として解析できる
    code.parse()
        .expect("generated code is always a valid token stream")
}

/// Generates `::core::compile_error!` that reports the message at the span.
fn compile_error(message: &str, span: Span) -> TokenStream {
    let mut message = Literal::string(message);
    message.set_span(span);
    let mut arguments = Group::new(
        Delimiter::Parenthesis,
        TokenStream::from(TokenTree::Literal(message)),
    );
    arguments.set_span(span);
    let path_separator = |span: Span| -> [TokenTree; 2] {
        let mut first = Punct::new(':', Spacing::Joint);
        first.set_span(span);
        let mut second = Punct::new(':', Spacing::Alone);
        second.set_span(span);
        [TokenTree::Punct(first), TokenTree::Punct(second)]
    };
    let mut bang = Punct::new('!', Spacing::Alone);
    bang.set_span(span);

    let mut tokens = Vec::new();
    tokens.extend(path_separator(span));
    tokens.push(TokenTree::Ident(Ident::new("core", span)));
    tokens.extend(path_separator(span));
    tokens.push(TokenTree::Ident(Ident::new("compile_error", span)));
    tokens.push(TokenTree::Punct(bang));
    tokens.push(TokenTree::Group(arguments));
    tokens.into_iter().collect()
}

#[cfg(test)]
mod test_parse_year {
    use super::*;

    // 4桁の数字で表した下限値、上限値およびその内側の年を解析できることを確認
    #[rstest::rstest]
    #[case("0001", 1)]
    #[case("0002", 2)]
    #[case("2026", 2026)]
    #[case("9998", 9998)]
    #[case("9999", 9999)]
    fn test_parse_year_accepts_valid_years(#[case] s: &str, #[case] expected: i32) {
        assert_eq!(parse_year(s), Ok(expected), "input {s:?}");
    }

    // 4桁の数字で表した範囲外の年を拒否することを確認
    #[test]
    fn test_parse_year_rejects_year_zero() {
        assert_eq!(parse_year("0000"), Err(ParseError::YearRange));
    }

    // 4桁の数字でない年を拒否することを確認
    #[rstest::rstest]
    #[case("")]
    #[case("1")]
    #[case("202")]
    #[case("10000")]
    #[case("-001")]
    #[case("+202")]
    #[case("20a6")]
    #[case("2026i32")]
    #[case("\"2026\"")]
    #[case("２０２６")]
    fn test_parse_year_rejects_malformed_years(#[case] s: &str) {
        assert_eq!(parse_year(s), Err(ParseError::YearFormat), "input {s:?}");
    }
}

#[cfg(test)]
mod test_parse_month {
    use super::*;

    // 2桁の数字で表した下限値、上限値およびその内側の月を解析できることを確認
    #[rstest::rstest]
    #[case("01", 1)]
    #[case("02", 2)]
    #[case("11", 11)]
    #[case("12", 12)]
    fn test_parse_month_accepts_valid_months(#[case] s: &str, #[case] expected: u8) {
        assert_eq!(parse_month(s), Ok(expected), "input {s:?}");
    }

    // 2桁の数字で表した範囲外の月を拒否することを確認
    #[rstest::rstest]
    #[case("00")]
    #[case("13")]
    #[case("99")]
    fn test_parse_month_rejects_out_of_range_months(#[case] s: &str) {
        assert_eq!(parse_month(s), Err(ParseError::MonthRange), "input {s:?}");
    }

    // 2桁の数字でない月を拒否することを確認
    #[rstest::rstest]
    #[case("")]
    #[case("1")]
    #[case("012")]
    #[case("1a")]
    #[case("12u8")]
    #[case("-1")]
    #[case("１２")]
    fn test_parse_month_rejects_malformed_months(#[case] s: &str) {
        assert_eq!(parse_month(s), Err(ParseError::MonthFormat), "input {s:?}");
    }
}

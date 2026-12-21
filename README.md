# year-month

[日本語](https://github.com/kuroyasu67/year-month/blob/main/README.ja.md)

`year-month` is a Rust library for handling a year and month without a day.
It provides year-month arithmetic, conversion to and from dates, and iteration over year-months and dates.

Dates are calculated with the [time](https://crates.io/crates/time) crate.

Supported year-months range from January of year 1 to December of year 9999.
Because a year-month outside this range cannot be constructed, a value of the `YearMonth` type is always a valid year-month.
Calculations whose result would be out of range return an error instead of panicking.

The fiscal year follows the Japanese convention: it starts in April, so January through March belong to the previous year's fiscal year.

## Features

- `macros`: enables the `year_month!` macro, which creates a `YearMonth` from a literal such as `year_month!(2026-12)` and checks it at compile time.
- `serde`: serializes and deserializes `YearMonth` as a string such as `"2025-02"`.

## Example

```rust
use std::str::FromStr as _;

use year_month::YearMonth;

fn main() -> Result<(), year_month::Error> {
    let ym = YearMonth::from_str("2025-11")?;

    // The year-month three months later
    assert_eq!(ym.add_months(3)?.to_string(), "2026-02");

    // The year-month three months earlier, using a negative number of months
    assert_eq!(ym.add_months(-3)?.to_string(), "2025-08");

    // The fiscal year that the year-month belongs to (fiscal years start in April)
    assert_eq!(YearMonth::new(2026, 1)?.fiscal_year(), 2025);

    // Iterate from November 2025 through January 2026
    let months: Vec<String> = ym
        .months_to(YearMonth::new(2026, 1)?)?
        .map(|ym| ym.to_string())
        .collect();
    assert_eq!(months, ["2025-11", "2025-12", "2026-01"]);

    // The number of days and the last day of the month
    let february = YearMonth::new(2024, 2)?;
    assert_eq!(february.days_in_month(), 29);
    assert_eq!(february.last_day().to_string(), "2024-02-29");

    Ok(())
}
```

## License

`year-month` is licensed under either of the [MIT License](https://github.com/kuroyasu67/year-month/blob/main/LICENSE-MIT) or the [Apache License 2.0](https://github.com/kuroyasu67/year-month/blob/main/LICENSE-APACHE), at your option.

## Development

See the [development guide](https://github.com/kuroyasu67/year-month/blob/main/docs/development.md) (in Japanese) for the tools and procedures used in development.

## Changelog

- v0.1.0
  - 2026-12-11
- v0.2.0
  - 2026-12-15
  - Changed the type of the `months` argument of `add_months` from `u32` to `i32`; a negative value now returns an earlier year-month.
  - Removed `sub_months`, which the change above made unnecessary.
- v0.3.0
  - 2026-12-16
  - Split `iter` into `months_to`, which iterates up to a given year-month, and `months_to_max`, which iterates up to `YearMonth::MAX`.
  - Split `dates_to_year_month` into `dates_to`, which iterates up to the last day of a given year-month, and `dates_to_max`, which iterates up to December 31, 9999.
  - Renamed the iterator types `YearMonthIterator` to `Months` and `DateIterator` to `Dates`.
  - Renamed `next` to `next_month` and `prev` to `previous_month`.
  - Renamed `first` to `first_day` and `last` to `last_day`.
  - Renamed `number_of_days` to `days_in_month`.
  - Renamed `Error::ToBeforeFrom` to `Error::EndBeforeStart`.
  - Public methods of `YearMonth` now take `self` instead of `&self`.
  - Made `year`, `month` and `fiscal_year` `const fn` so that they can be used to initialize constants.
- v0.3.1
  - 2026-12-16
  - Translated the README and the rustdoc comments into English, and moved the Japanese README to README.ja.md.
  - First release on crates.io.
- v0.3.2
  - 2026-12-21
  - Added the `year_month!` macro, enabled by the `macros` feature

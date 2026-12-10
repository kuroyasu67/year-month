//! 年月ライブラリ
//!
//! このクレートは[time](https://crates.io/crates/time)に依存しています。
//!
//! 年は1年から9999年まで対応しています。

use std::cmp::Ordering;

use time::macros::date;
use time::{Date, Month};

/// 年月
///
/// 年は[`MIN_YEAR`]から[`MAX_YEAR`]まで、月は1から12までであることを、
/// [`YearMonth::new`]などの構築処理が保証する。
/// フィールドは非公開であるため、範囲外の値を持つ年月を直接構築できない。
///
/// ```compile_fail
/// use year_month::YearMonth;
/// let ym = YearMonth { year: 2025, month: 13 };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct YearMonth {
    year: i32,
    month: u8,
}

/// 年月操作エラー
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum YearMonthError {
    #[error("The year is invalid: {0}")]
    InvalidYear(i32),
    #[error("The month is invalid: {0}")]
    InvalidMonth(u8),
    #[error("The string format is invalid: {0}")]
    InvalidFormat(String),
    #[error("The string format of year is invalid: {0}")]
    InvalidYearFormat(String),
    #[error("The string format of month is invalid: {0}")]
    InvalidMonthFormat(String),
    #[error("The year is out of range: {0}")]
    OutOfYearRange(i32),
    #[error("The YearMonth specified when constructing an iterator must be greater or equal")]
    IteratorError,
}

/// 年月操作結果
pub type YearMonthResult<T> = Result<T, YearMonthError>;

/// 年の最小値
pub const MIN_YEAR: i32 = 1;
/// 年の最大値
pub const MAX_YEAR: i32 = 9999;

impl YearMonth {
    /// コンストラクタ
    ///
    /// # 引数
    ///
    /// * `year` - 年
    /// * `month` - 月
    ///
    /// ```
    /// use year_month::{YearMonth, YearMonthError};
    /// let ym = YearMonth::new(2025, 2).unwrap();
    /// assert_eq!(ym.year(), 2025);
    /// assert_eq!(ym.month(), 2);
    /// let ym = YearMonth::new(0, 1);
    /// assert_eq!(ym.err().unwrap(), YearMonthError::InvalidYear(0));
    /// let ym = YearMonth::new(1, 13);
    /// assert_eq!(ym.err().unwrap(), YearMonthError::InvalidMonth(13));
    /// ```
    pub fn new(year: i32, month: u8) -> YearMonthResult<Self> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
            return Err(YearMonthError::InvalidYear(year));
        }
        if !(1..=12).contains(&month) {
            return Err(YearMonthError::InvalidMonth(month));
        }
        Ok(Self { year, month })
    }

    /// 年を返します。
    ///
    /// ```
    /// use year_month::YearMonth;
    /// let ym = YearMonth::new(2025, 2).unwrap();
    /// assert_eq!(ym.year(), 2025);
    /// ```
    pub fn year(&self) -> i32 {
        self.year
    }

    /// 月を返します。
    ///
    /// ```
    /// use year_month::YearMonth;
    /// let ym = YearMonth::new(2025, 2).unwrap();
    /// assert_eq!(ym.month(), 2);
    /// ```
    pub fn month(&self) -> u8 {
        self.month
    }

    fn time_month(&self) -> Month {
        // 構築処理が月を1から12に制限しているため、変換は失敗しない
        Month::try_from(self.month).expect("month is always between 1 and 12")
    }

    /// 次の年月を返します。
    ///
    /// # 戻り値
    ///
    /// 次の年月
    ///
    /// ```
    /// use year_month::{YearMonth, YearMonthError};
    /// assert_eq!(YearMonth::new(2025, 2).unwrap().next().unwrap(), YearMonth::new(2025, 3).unwrap());
    /// assert_eq!(YearMonth::new(2025, 12).unwrap().next().unwrap(), YearMonth::new(2026, 1).unwrap());
    /// assert_eq!(YearMonth::new(9999, 12).unwrap().next().err().unwrap(), YearMonthError::OutOfYearRange(10000));
    /// ```
    pub fn next(&self) -> YearMonthResult<Self> {
        let mut year = self.year;
        let mut month = self.month + 1;
        if month == 13 {
            month = 1;
            year += 1;
        }
        match MAX_YEAR < year {
            true => Err(YearMonthError::OutOfYearRange(year)),
            false => Ok(Self { year, month }),
        }
    }

    /// 前の年月を返します。
    ///
    /// # 戻り値
    ///
    /// 前の年月
    ///
    /// ```
    /// use year_month::{YearMonth, YearMonthError};
    /// assert_eq!(YearMonth::new(2025, 2).unwrap().prev().unwrap(), YearMonth::new(2025, 1).unwrap());
    /// assert_eq!(YearMonth::new(2025, 1).unwrap().prev().unwrap(), YearMonth::new(2024, 12).unwrap());
    /// assert_eq!(YearMonth::new(1, 1).unwrap().prev().err().unwrap(), YearMonthError::OutOfYearRange(0));
    /// ```
    pub fn prev(&self) -> YearMonthResult<Self> {
        let mut year = self.year;
        let mut month = self.month - 1;
        if month == 0 {
            month = 12;
            year -= 1;
        }
        match year < MIN_YEAR {
            true => Err(YearMonthError::OutOfYearRange(year)),
            false => Ok(Self { year, month }),
        }
    }

    /// 年月の日付の数を返します。
    ///
    /// # 戻り値
    ///
    /// 日付の数
    ///
    /// ```
    /// use year_month::YearMonth;
    /// assert_eq!(YearMonth::new(2025, 2).unwrap().number_of_days(), 28);
    /// assert_eq!(YearMonth::new(2024, 2).unwrap().number_of_days(), 29);
    /// ```
    pub fn number_of_days(&self) -> u8 {
        self.time_month().length(self.year)
    }

    /// 指定した年月までの年月を走査するイテレーターを返します。
    ///
    /// # 戻り値
    ///
    /// * `to` - Some(YearMonth)の場合は、その年月まで、Noneの場合はイテレーターは9999年12月までを走査するイテレーター
    ///
    /// ```
    /// use year_month::YearMonth;
    /// let from = YearMonth::new(2025, 12).unwrap();
    /// let to = YearMonth::new(2026, 2).unwrap();
    /// let expected = [
    ///     YearMonth::new(2025, 12).unwrap(),
    ///     YearMonth::new(2026, 1).unwrap(),
    ///     YearMonth::new(2026, 2).unwrap(),
    /// ];
    /// let iter = from.iter(Some(to)).unwrap();
    /// for (actual, expected) in iter.zip(expected) {
    ///     assert_eq!(actual, expected);
    /// }
    ///
    /// let from = YearMonth::new(9999, 11).unwrap();
    /// let expected = [
    ///     YearMonth::new(9999, 11).unwrap(),
    ///     YearMonth::new(9999, 12).unwrap(),
    /// ];
    /// let iter = from.iter(None).unwrap();
    /// for (actual, expected) in iter.zip(expected) {
    ///     assert_eq!(actual, expected);
    /// }
    /// ```
    pub fn iter(&self, to: Option<YearMonth>) -> YearMonthResult<YearMonthIterator> {
        if to.is_some() && to.unwrap() < *self {
            return Err(YearMonthError::IteratorError);
        }
        let end = match to {
            Some(ym) => ym,
            None => YearMonth {
                year: MAX_YEAR,
                month: 12,
            },
        };
        Ok(YearMonthIterator::new(*self, end))
    }

    /// 年月の最初の日付を返します。
    ///
    /// # 戻り値
    ///
    /// 年月の最初の日付
    ///
    /// ```
    /// use time::macros::date;
    /// use year_month::YearMonth;
    /// let ym = YearMonth::new(2025, 2).unwrap();
    /// assert_eq!(ym.first(), date!(2025 - 02 - 01));
    /// ```
    pub fn first(&self) -> Date {
        // 構築処理が年と月を有効な範囲に制限しているため、各月の1日は必ず存在する
        Date::from_calendar_date(self.year, self.time_month(), 1)
            .expect("the first day of a valid year and month always exists")
    }

    /// 年月の最後の日付を返します。
    ///
    /// # 戻り値
    ///
    /// 年月の最後の日付
    ///
    /// ```
    /// use time::macros::date;
    /// use year_month::YearMonth;
    /// let ym = YearMonth::new(2025, 2).unwrap();
    /// assert_eq!(ym.last(), date!(2025 - 02 - 28));
    /// let ym = YearMonth::new(2024, 2).unwrap();
    /// assert_eq!(ym.last(), date!(2024 - 02 - 29));
    /// ```
    pub fn last(&self) -> Date {
        let days = self.number_of_days();
        // 日数は年と月から求めた値であるため、その月の末日は必ず存在する
        Date::from_calendar_date(self.year, self.time_month(), days)
            .expect("the last day of a valid year and month always exists")
    }

    /// 年月が日付を含むか確認します。
    ///
    /// # 引数
    ///
    /// * `date` - 確認する日付
    ///
    /// # 戻り値
    ///
    /// 年月が日付を含む場合は`true`、含まない場合は`false`
    /// ```
    /// use time::macros::date;
    /// use year_month::YearMonth;
    /// let ym = YearMonth::new(2025, 2).unwrap();
    /// assert!(ym.contains(date!(2025 - 02 - 01)));
    /// assert!(ym.contains(date!(2025 - 02 - 28)));
    /// assert!(!ym.contains(date!(2025 - 01 - 31)));
    /// assert!(!ym.contains(date!(2025 - 03 - 01)));
    pub fn contains(&self, date: Date) -> bool {
        self.year == date.year() && self.month == date.month() as u8
    }

    /// 年月の日付を走査するイテレータを返します。
    ///
    /// # 戻り値
    ///
    /// 年月の日付を走査するイテレータ
    /// ```
    /// use time::macros::date;
    /// use year_month::YearMonth;
    /// let ym = YearMonth::new(2025, 2).unwrap();
    /// let mut expected = date!(2025 - 02 - 01);
    /// for actual in ym.dates() {
    ///     assert_eq!(actual, expected);
    ///     expected = expected.next_day().unwrap();
    /// }
    pub fn dates(&self) -> DateIterator {
        DateIterator::new(self.first(), self.last())
    }

    /// 年月の最初の日付から、引数の年月の最後の日付までを走査するイテレータを返します。
    ///
    /// # 引数
    ///
    /// * `to` - Some(YearMonth)の場合は、その年月の最後の日付まで、Noneの場合はイテレーターは`9999-12-31`までを走査するイテレーター
    ///
    /// # 戻り値
    ///
    /// 年月の最初の日付から、日付を走査するイテレーター
    ///
    /// ```
    /// use time::macros::date;
    /// use year_month::YearMonth;
    /// let from = YearMonth::new(2025, 2).unwrap();
    /// let to = YearMonth::new(2025, 3).unwrap();
    /// let mut expected = date!(2025 - 02 - 01);
    /// for actual in from.dates_to_year_month(Some(to)).unwrap() {
    ///     assert_eq!(actual, expected);
    ///     expected = expected.next_day().unwrap();
    /// }
    ///
    /// let from = YearMonth::new(9999, 11).unwrap();
    /// let mut expected = Some(date!(9999 - 11 - 01));
    /// for actual in from.dates_to_year_month(None).unwrap() {
    ///     assert_eq!(actual, expected.unwrap());
    ///     expected = expected.unwrap().next_day()
    /// }
    pub fn dates_to_year_month(&self, to: Option<YearMonth>) -> YearMonthResult<DateIterator> {
        // 引数toの年月は、この年月以降の年月でなければならない
        if to.is_some() && to.unwrap() < *self {
            return Err(YearMonthError::IteratorError);
        }
        let end = match to {
            Some(to) => to.last(),
            None => date!(9999 - 12 - 31),
        };
        Ok(DateIterator::new(self.first(), end))
    }
}

impl std::str::FromStr for YearMonth {
    type Err = YearMonthError;

    /// 年と月をハイフンでつなげた文字列から年月を構築する。
    ///
    /// # 引数
    ///
    /// * `s` - 年月を生成する文字列
    ///
    /// # 戻り値
    ///
    /// 年月
    ///
    /// ```
    /// use std::str::FromStr as _;
    /// use year_month::YearMonth;
    /// let ym = YearMonth::from_str("2025-02").unwrap();
    /// assert_eq!(ym, YearMonth::new(2025, 2).unwrap());
    /// let ym = YearMonth::from_str("1-02").unwrap();
    /// assert_eq!(ym, YearMonth::new(1, 2).unwrap());
    /// ```
    fn from_str(s: &str) -> YearMonthResult<Self> {
        let (year, month) = s
            .split_once('-')
            .ok_or(YearMonthError::InvalidFormat(s.into()))?;
        let year = year
            .parse::<i32>()
            .map_err(|_| YearMonthError::InvalidYearFormat(year.into()))?;
        let month = month
            .parse::<u8>()
            .map_err(|_| YearMonthError::InvalidMonthFormat(month.into()))?;
        Self::new(year, month)
    }
}

impl std::fmt::Display for YearMonth {
    /// ```
    /// use year_month::YearMonth;
    /// let ym = YearMonth::new(2025, 2).unwrap();
    /// assert_eq!(ym.to_string(), "2025-02");
    /// let ym = YearMonth::new(1, 2).unwrap();
    /// assert_eq!(ym.to_string(), "1-02");
    /// ```
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}-{:02}", self.year, self.month)
    }
}

impl Ord for YearMonth {
    fn cmp(&self, other: &Self) -> Ordering {
        let result = self.year.cmp(&other.year);
        if result != Ordering::Equal {
            return result;
        }
        self.month.cmp(&other.month)
    }
}

impl PartialOrd for YearMonth {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// 年月イテレーター
pub struct YearMonthIterator {
    cur: Option<YearMonth>,
    end: YearMonth,
}

impl YearMonthIterator {
    fn new(begin: YearMonth, end: YearMonth) -> Self {
        Self {
            cur: Some(begin),
            end,
        }
    }
}

impl Iterator for YearMonthIterator {
    type Item = YearMonth;

    fn next(&mut self) -> Option<Self::Item> {
        self.cur?;
        let result = self.cur;
        self.cur = match self.cur.unwrap().next() {
            Ok(ym) => {
                if ym <= self.end {
                    Some(ym)
                } else {
                    None
                }
            }
            Err(_) => None,
        };
        result
    }
}

/// 日付イテレーター
pub struct DateIterator {
    cur: Option<Date>,
    end: Date,
}

impl DateIterator {
    fn new(begin: Date, end: Date) -> Self {
        Self {
            cur: Some(begin),
            end,
        }
    }
}

impl Iterator for DateIterator {
    type Item = Date;

    fn next(&mut self) -> Option<Self::Item> {
        self.cur?;
        match self.cur.unwrap() <= self.end {
            true => {
                let result = self.cur;
                self.cur = self.cur.unwrap().next_day();
                result
            }
            false => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr as _;

    use time::macros::date;

    use super::*;

    #[rstest::rstest]
    #[case(1, 1)]
    #[case(9998, 12)]
    #[case(2025, 2)]
    fn year_month_new_ok(#[case] year: i32, #[case] month: u8) {
        let ym = YearMonth::new(year, month);
        assert!(ym.is_ok());
        let ym = ym.unwrap();
        assert_eq!(ym.year(), year);
        assert_eq!(ym.month(), month);
    }

    #[rstest::rstest]
    #[case(0, 12, YearMonthError::InvalidYear(0))]
    #[case(10000, 1, YearMonthError::InvalidYear(10000))]
    #[case(2025, 0, YearMonthError::InvalidMonth(0))]
    #[case(2025, 13, YearMonthError::InvalidMonth(13))]
    fn year_month_new_err(#[case] year: i32, #[case] month: u8, #[case] expected: YearMonthError) {
        let ym = YearMonth::new(year, month);
        let error = ym.err().unwrap();
        assert_eq!(error, expected);
    }

    #[rstest::rstest]
    #[case("1-1", YearMonth::new(1,1).unwrap())]
    #[case("1-01", YearMonth::new(1,1).unwrap())]
    #[case("2025-02", YearMonth::new(2025,2).unwrap())]
    fn year_month_from_str_ok(#[case] s: &str, #[case] expected: YearMonth) {
        assert_eq!(YearMonth::from_str(s).unwrap(), expected);
    }

    #[rstest::rstest]
    #[case("2025", YearMonthError::InvalidFormat("2025".into()))]
    #[case("-1", YearMonthError::InvalidYearFormat("".into()))]
    #[case("xxxx-1", YearMonthError::InvalidYearFormat("xxxx".into()))]
    #[case("2025-", YearMonthError::InvalidMonthFormat("".into()))]
    #[case("2025-xx", YearMonthError::InvalidMonthFormat("xx".into()))]
    fn year_month_from_str_err(#[case] s: &str, #[case] expected: YearMonthError) {
        use std::str::FromStr as _;
        assert_eq!(YearMonth::from_str(s).err().unwrap(), expected);
    }

    #[rstest::rstest]
    #[case(YearMonth::new(1, 1).unwrap(), "1-01")]
    #[case(YearMonth::new(2025, 12).unwrap(), "2025-12")]
    fn year_month_to_string_ok(#[case] ym: YearMonth, #[case] expected: &str) {
        assert_eq!(ym.to_string(), expected);
    }

    #[rstest::rstest]
    #[case(YearMonth::new(2025, 1).unwrap(), YearMonth::new(2024, 12).unwrap(), Ordering::Greater)]
    #[case(YearMonth::new(2024, 12).unwrap(), YearMonth::new(2025, 1).unwrap(), Ordering::Less)]
    #[case(YearMonth::new(2025, 1).unwrap(), YearMonth::new(2025, 1).unwrap(), Ordering::Equal)]
    fn year_month_ord_ok(
        #[case] lhs: YearMonth,
        #[case] rhs: YearMonth,
        #[case] expected: Ordering,
    ) {
        assert_eq!(
            lhs.cmp(&rhs),
            expected,
            "lhs:{lhs}, rhs:{rhs}, expected:{expected:?}"
        );
    }

    #[rstest::rstest]
    #[case(YearMonth::new(1, 12).unwrap(), YearMonth::new(2, 1).unwrap())]
    #[case(YearMonth::new(2025, 2).unwrap(), YearMonth::new(2025, 3).unwrap())]
    #[case(YearMonth::new(9999, 11).unwrap(), YearMonth::new(9999, 12).unwrap())]
    fn year_month_next_ok(#[case] ym: YearMonth, #[case] expected: YearMonth) {
        assert_eq!(ym.next().unwrap(), expected);
    }

    #[test]
    fn year_month_next_err() {
        let ym = YearMonth::new(9999, 12).unwrap();
        assert_eq!(
            ym.next().err().unwrap(),
            YearMonthError::OutOfYearRange(10000)
        );
    }

    #[rstest::rstest]
    #[case(YearMonth::new(1, 12).unwrap(), YearMonth::new(1, 11).unwrap())]
    #[case(YearMonth::new(2025, 1).unwrap(), YearMonth::new(2024, 12).unwrap())]
    fn year_month_prev_ok(#[case] ym: YearMonth, #[case] expected: YearMonth) {
        assert_eq!(ym.prev().unwrap(), expected);
    }

    #[test]
    fn year_month_prev_err() {
        let ym = YearMonth::new(1, 1).unwrap();
        assert_eq!(ym.prev().err().unwrap(), YearMonthError::OutOfYearRange(0));
    }

    #[rstest::rstest]
    #[case(YearMonth::new(2025, 1).unwrap(), 31)]
    #[case(YearMonth::new(2025, 2).unwrap(), 28)]
    #[case(YearMonth::new(2025, 3).unwrap(), 31)]
    #[case(YearMonth::new(2025, 4).unwrap(), 30)]
    #[case(YearMonth::new(2025, 5).unwrap(), 31)]
    #[case(YearMonth::new(2025, 6).unwrap(), 30)]
    #[case(YearMonth::new(2025, 7).unwrap(), 31)]
    #[case(YearMonth::new(2025, 8).unwrap(), 31)]
    #[case(YearMonth::new(2025, 9).unwrap(), 30)]
    #[case(YearMonth::new(2025, 10).unwrap(), 31)]
    #[case(YearMonth::new(2025, 11).unwrap(), 30)]
    #[case(YearMonth::new(2025, 12).unwrap(), 31)]
    #[case(YearMonth::new(2024, 2).unwrap(), 29)]
    fn year_month_number_of_days(#[case] ym: YearMonth, #[case] expected: u8) {
        assert_eq!(ym.number_of_days(), expected);
    }

    #[test]
    fn year_month_iter_ok_if_specified_greater_year_month() {
        let from = YearMonth::new(2024, 1).unwrap();
        let to = YearMonth::new(2025, 12).unwrap();
        let mut expected = vec![];
        for year in 2024..=2025 {
            for month in 1..=12 {
                expected.push(YearMonth::new(year, month).unwrap());
            }
        }
        let actual = from.iter(Some(to)).unwrap();
        for (a, e) in actual.zip(expected) {
            assert_eq!(a, e);
        }
    }

    #[test]
    fn year_month_iter_ok_if_specified_same_year_month() {
        let from = YearMonth::new(2025, 1).unwrap();
        let to = YearMonth::new(2025, 1).unwrap();
        let mut actual = from.iter(Some(to)).unwrap();
        assert_eq!(actual.next().unwrap(), YearMonth::new(2025, 1).unwrap());
    }

    #[test]
    fn year_month_iter_err_if_specified_less_year_month() {
        let from = YearMonth::new(2025, 2).unwrap();
        let to = YearMonth::new(2025, 1).unwrap();
        let actual = from.iter(Some(to));
        assert_eq!(actual.err().unwrap(), YearMonthError::IteratorError);
    }

    #[test]
    fn year_month_first_ok() {
        let ym = YearMonth::new(2025, 2).unwrap();
        assert_eq!(ym.first(), date!(2025 - 02 - 1));
    }

    #[rstest::rstest]
    #[case(YearMonth::new(2025, 1).unwrap(), date!(2025 - 01 - 31))]
    #[case(YearMonth::new(2025, 2).unwrap(), date!(2025 - 02 - 28))]
    #[case(YearMonth::new(2025, 11).unwrap(), date!(2025 - 11 - 30))]
    #[case(YearMonth::new(2024, 2).unwrap(), date!(2024 - 02 - 29))]
    fn year_month_last_ok(#[case] ym: YearMonth, #[case] expected: Date) {
        assert_eq!(ym.last(), expected);
    }

    #[rstest::rstest]
    #[case(YearMonth::new(2025, 2).unwrap(), date!(2025 - 02 - 01), true)]
    #[case(YearMonth::new(2025, 2).unwrap(), date!(2025 - 02 - 28), true)]
    #[case(YearMonth::new(2025, 2).unwrap(), date!(2025 - 01 - 31), false)]
    #[case(YearMonth::new(2025, 2).unwrap(), date!(2025 - 03 - 01), false)]
    fn year_month_contains_ok(#[case] ym: YearMonth, #[case] date: Date, #[case] expected: bool) {
        assert_eq!(ym.contains(date), expected);
    }

    #[test]
    fn year_month_dates_ok() {
        let ym = YearMonth::new(2025, 2).unwrap();
        let expected_dates = [
            date!(2025 - 02 - 01),
            date!(2025 - 02 - 02),
            date!(2025 - 02 - 03),
            date!(2025 - 02 - 04),
            date!(2025 - 02 - 05),
            date!(2025 - 02 - 06),
            date!(2025 - 02 - 07),
            date!(2025 - 02 - 08),
            date!(2025 - 02 - 09),
            date!(2025 - 02 - 10),
            date!(2025 - 02 - 11),
            date!(2025 - 02 - 12),
            date!(2025 - 02 - 13),
            date!(2025 - 02 - 14),
            date!(2025 - 02 - 15),
            date!(2025 - 02 - 16),
            date!(2025 - 02 - 17),
            date!(2025 - 02 - 18),
            date!(2025 - 02 - 19),
            date!(2025 - 02 - 20),
            date!(2025 - 02 - 21),
            date!(2025 - 02 - 22),
            date!(2025 - 02 - 23),
            date!(2025 - 02 - 24),
            date!(2025 - 02 - 25),
            date!(2025 - 02 - 26),
            date!(2025 - 02 - 27),
            date!(2025 - 02 - 28),
        ];
        let dates = ym.dates().collect::<Vec<Date>>();
        assert_eq!(dates.len(), expected_dates.len());
        for (date, expected) in dates.iter().zip(expected_dates) {
            assert_eq!(*date, expected);
        }
    }

    #[test]
    fn dates_to_year_month_ok_when_specified_to() {
        let from = YearMonth::new(2023, 12).unwrap();
        let to = YearMonth::new(2024, 2).unwrap();
        let dates = from
            .dates_to_year_month(Some(to))
            .unwrap()
            .collect::<Vec<Date>>();
        // 2023年12月
        let december = dates
            .iter()
            .filter(|d| d.month() == Month::December)
            .collect::<Vec<&Date>>();
        assert_eq!(december.len(), 31);
        // 2023年1月
        let january = dates
            .iter()
            .filter(|d| d.month() == Month::January)
            .collect::<Vec<&Date>>();
        assert_eq!(january.len(), 31);
        // 2023年2月
        let february = dates
            .iter()
            .filter(|d| d.month() == Month::February)
            .collect::<Vec<&Date>>();
        assert_eq!(february.len(), 29);
    }

    #[test]
    fn dates_to_year_month_ok_when_not_specified_to() {
        let from = YearMonth::new(9999, 11).unwrap();
        let dates = from
            .dates_to_year_month(None)
            .unwrap()
            .collect::<Vec<Date>>();
        // 9999年11月
        let november = dates
            .iter()
            .filter(|d| d.month() == Month::November)
            .collect::<Vec<&Date>>();
        assert_eq!(november.len(), 30);
        // 9999年12月
        let december = dates
            .iter()
            .filter(|d| d.month() == Month::December)
            .collect::<Vec<&Date>>();
        assert_eq!(december.len(), 31);
    }

    #[test]
    fn dates_to_year_month_err() {
        let from = YearMonth::new(2025, 2).unwrap();
        let to = YearMonth::new(2025, 1).unwrap();
        assert_eq!(
            from.dates_to_year_month(Some(to)).err().unwrap(),
            YearMonthError::IteratorError
        );
    }
}

#[cfg(test)]
mod test_year_month_new {
    use super::*;

    // 年と月の下限値および上限値で年月を構築できることを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, 1)]
    #[case(MIN_YEAR, 12)]
    #[case(MAX_YEAR, 1)]
    #[case(MAX_YEAR, 12)]
    fn test_new_accepts_boundary_values(
        #[case] year: i32,
        #[case] month: u8,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!((ym.year(), ym.month()), (year, month));
        Ok(())
    }

    // 型の極値を含む範囲外の年と月を拒否し、年と月の両方が不正な場合は年のエラーを返すことを確認
    #[rstest::rstest]
    #[case(i32::MIN, 1, YearMonthError::InvalidYear(i32::MIN))]
    #[case(-1, 1, YearMonthError::InvalidYear(-1))]
    #[case(i32::MAX, 1, YearMonthError::InvalidYear(i32::MAX))]
    #[case(2025, u8::MAX, YearMonthError::InvalidMonth(u8::MAX))]
    #[case(0, 0, YearMonthError::InvalidYear(0))]
    #[case(10000, 13, YearMonthError::InvalidYear(10000))]
    fn test_new_rejects_out_of_range_values(
        #[case] year: i32,
        #[case] month: u8,
        #[case] expected: YearMonthError,
    ) {
        assert_eq!(YearMonth::new(year, month), Err(expected));
    }
}

#[cfg(test)]
mod test_year_month_next {
    use super::*;

    // 年をまたぐ場合と上限の前年をまたぐ場合に、次の年月を返すことを確認
    #[rstest::rstest]
    #[case((2025, 12), (2026, 1))]
    #[case((9998, 12), (9999, 1))]
    #[case((MIN_YEAR, 1), (MIN_YEAR, 2))]
    fn test_next_returns_following_year_month(
        #[case] (year, month): (i32, u8),
        #[case] (expected_year, expected_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(ym.next()?, YearMonth::new(expected_year, expected_month)?);
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_prev {
    use super::*;

    // 同じ年の中、年をまたぐ場合および下限と上限の付近で、前の年月を返すことを確認
    #[rstest::rstest]
    #[case((2025, 2), (2025, 1))]
    #[case((MIN_YEAR, 2), (MIN_YEAR, 1))]
    #[case((2, 1), (MIN_YEAR, 12))]
    #[case((MAX_YEAR, 12), (MAX_YEAR, 11))]
    #[case((MAX_YEAR, 1), (9998, 12))]
    fn test_prev_returns_preceding_year_month(
        #[case] (year, month): (i32, u8),
        #[case] (expected_year, expected_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(ym.prev()?, YearMonth::new(expected_year, expected_month)?);
        Ok(())
    }

    // 次の年月の前の年月が元の年月に戻ることを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, 1)]
    #[case(2025, 12)]
    #[case(9999, 11)]
    fn test_prev_of_next_is_identity(#[case] year: i32, #[case] month: u8) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(ym.next()?.prev()?, ym);
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_number_of_days {
    use super::*;

    // 4、100および400で割り切れるかどうかによるうるう年の規則に従い、2月の日数を返すことを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, 28)]
    #[case(4, 29)]
    #[case(1900, 28)]
    #[case(2000, 29)]
    #[case(2023, 28)]
    #[case(2024, 29)]
    #[case(2100, 28)]
    #[case(9996, 29)]
    #[case(MAX_YEAR, 28)]
    fn test_number_of_days_follows_leap_year_rule(
        #[case] year: i32,
        #[case] expected: u8,
    ) -> anyhow::Result<()> {
        assert_eq!(YearMonth::new(year, 2)?.number_of_days(), expected);
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_iter {
    use super::*;

    fn year_months(values: &[(i32, u8)]) -> anyhow::Result<Vec<YearMonth>> {
        let result: Result<Vec<YearMonth>, YearMonthError> = values
            .iter()
            .map(|&(year, month)| YearMonth::new(year, month))
            .collect();
        Ok(result?)
    }

    // 終了の年月を指定した場合、開始から終了までの年月を過不足なく返すことを確認
    #[rstest::rstest]
    #[case((2025, 1), (2025, 1), vec![(2025, 1)])]
    #[case((2025, 1), (2025, 2), vec![(2025, 1), (2025, 2)])]
    #[case((2024, 12), (2025, 1), vec![(2024, 12), (2025, 1)])]
    #[case((9999, 12), (9999, 12), vec![(9999, 12)])]
    fn test_iter_yields_exact_range_when_to_specified(
        #[case] (from_year, from_month): (i32, u8),
        #[case] (to_year, to_month): (i32, u8),
        #[case] expected: Vec<(i32, u8)>,
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(from_year, from_month)?;
        let to = YearMonth::new(to_year, to_month)?;
        let actual: Vec<YearMonth> = from.iter(Some(to))?.collect();
        assert_eq!(actual, year_months(&expected)?);
        Ok(())
    }

    // 2年分を走査した場合、24個の年月を昇順に返すことを確認
    #[test]
    fn test_iter_yields_all_months_over_two_years() -> anyhow::Result<()> {
        let from = YearMonth::new(2024, 1)?;
        let to = YearMonth::new(2025, 12)?;
        let actual: Vec<YearMonth> = from.iter(Some(to))?.collect();
        assert_eq!(actual.len(), 24);
        assert_eq!(actual.first(), Some(&from));
        assert_eq!(actual.last(), Some(&to));
        assert!(actual.windows(2).all(|pair| pair[0] < pair[1]));
        Ok(())
    }

    // 終了の年月を指定しない場合、9999年12月まで走査して終了することを確認
    #[rstest::rstest]
    #[case((9999, 11), vec![(9999, 11), (9999, 12)])]
    #[case((9999, 12), vec![(9999, 12)])]
    fn test_iter_yields_until_max_when_to_not_specified(
        #[case] (year, month): (i32, u8),
        #[case] expected: Vec<(i32, u8)>,
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(year, month)?;
        let actual: Vec<YearMonth> = from.iter(None)?.collect();
        assert_eq!(actual, year_months(&expected)?);
        Ok(())
    }

    // 走査を終えたイテレーターが、その後もNoneを返し続けることを確認
    #[test]
    fn test_iter_keeps_returning_none_after_exhausted() -> anyhow::Result<()> {
        let from = YearMonth::new(2025, 1)?;
        let mut iter = from.iter(Some(from))?;
        assert_eq!(iter.next(), Some(from));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
        Ok(())
    }

    // 終了の年月が開始の年月より前の場合、エラーを返すことを確認
    #[rstest::rstest]
    #[case((2025, 1), (2024, 12))]
    #[case((2025, 1), (2024, 1))]
    #[case((MIN_YEAR, 2), (MIN_YEAR, 1))]
    fn test_iter_rejects_to_before_from(
        #[case] (from_year, from_month): (i32, u8),
        #[case] (to_year, to_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(from_year, from_month)?;
        let to = YearMonth::new(to_year, to_month)?;
        assert!(matches!(
            from.iter(Some(to)),
            Err(YearMonthError::IteratorError)
        ));
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_first {
    use super::*;

    // 年の下限、通常の年および年の上限で、年月の最初の日付を返すことを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 1), (MIN_YEAR, Month::January))]
    #[case((2025, 12), (2025, Month::December))]
    #[case((MAX_YEAR, 12), (MAX_YEAR, Month::December))]
    fn test_first_returns_first_day(
        #[case] (year, month): (i32, u8),
        #[case] (expected_year, expected_month): (i32, Month),
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        let expected = Date::from_calendar_date(expected_year, expected_month, 1)?;
        assert_eq!(ym.first(), expected);
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_last {
    use super::*;

    // 年の下限と上限、およびうるう年の例外にあたる年で、年月の最後の日付を返すことを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 1), (MIN_YEAR, Month::January, 31))]
    #[case((MAX_YEAR, 12), (MAX_YEAR, Month::December, 31))]
    #[case((1900, 2), (1900, Month::February, 28))]
    #[case((2000, 2), (2000, Month::February, 29))]
    #[case((2025, 4), (2025, Month::April, 30))]
    fn test_last_returns_last_day(
        #[case] (year, month): (i32, u8),
        #[case] (expected_year, expected_month, expected_day): (i32, Month, u8),
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        let expected = Date::from_calendar_date(expected_year, expected_month, expected_day)?;
        assert_eq!(ym.last(), expected);
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_contains {
    use super::*;

    // 年と月の両方が一致する日付だけを含むと判定することを確認
    #[rstest::rstest]
    #[case((2025, Month::February, 15), true)]
    #[case((2024, Month::February, 15), false)]
    #[case((2026, Month::February, 1), false)]
    #[case((2025, Month::March, 1), false)]
    #[case((2025, Month::January, 31), false)]
    fn test_contains_requires_same_year_and_month(
        #[case] (year, month, day): (i32, Month, u8),
        #[case] expected: bool,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(2025, 2)?;
        let date = Date::from_calendar_date(year, month, day)?;
        assert_eq!(ym.contains(date), expected);
        Ok(())
    }

    // 年月の最初の日付と最後の日付を含むと判定することを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, 1)]
    #[case(2024, 2)]
    #[case(MAX_YEAR, 12)]
    fn test_contains_first_and_last_day(
        #[case] year: i32,
        #[case] month: u8,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert!(ym.contains(ym.first()));
        assert!(ym.contains(ym.last()));
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_dates {
    use super::*;

    // 28日、29日、30日および31日の月で、最初の日付から最後の日付までを過不足なく返すことを確認
    #[rstest::rstest]
    #[case(2025, 2, 28)]
    #[case(2024, 2, 29)]
    #[case(2025, 4, 30)]
    #[case(2025, 1, 31)]
    #[case(MIN_YEAR, 1, 31)]
    #[case(MAX_YEAR, 12, 31)]
    fn test_dates_yields_every_day_of_month(
        #[case] year: i32,
        #[case] month: u8,
        #[case] expected_len: usize,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        let dates: Vec<Date> = ym.dates().collect();
        assert_eq!(dates.len(), expected_len);
        assert_eq!(dates.first(), Some(&ym.first()));
        assert_eq!(dates.last(), Some(&ym.last()));
        assert!(dates.iter().all(|&date| ym.contains(date)));
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_dates_to_year_month {
    use super::*;

    // 終了の年月を指定した場合、開始の年月の初日から終了の年月の末日までを過不足なく返すことを確認
    #[rstest::rstest]
    #[case((2025, 2), (2025, 2), 28)]
    #[case((2025, 2), (2025, 3), 59)]
    #[case((2023, 12), (2024, 2), 91)]
    #[case((MAX_YEAR, 12), (MAX_YEAR, 12), 31)]
    fn test_dates_to_year_month_yields_exact_range(
        #[case] (from_year, from_month): (i32, u8),
        #[case] (to_year, to_month): (i32, u8),
        #[case] expected_len: usize,
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(from_year, from_month)?;
        let to = YearMonth::new(to_year, to_month)?;
        let dates: Vec<Date> = from.dates_to_year_month(Some(to))?.collect();
        assert_eq!(dates.len(), expected_len);
        assert_eq!(dates.first(), Some(&from.first()));
        assert_eq!(dates.last(), Some(&to.last()));
        assert!(dates
            .windows(2)
            .all(|pair| pair[0].next_day() == Some(pair[1])));
        Ok(())
    }

    // 終了の年月を指定しない場合、9999年12月31日まで走査して終了することを確認
    #[test]
    fn test_dates_to_year_month_yields_until_max_date() -> anyhow::Result<()> {
        let from = YearMonth::new(MAX_YEAR, 12)?;
        let dates: Vec<Date> = from.dates_to_year_month(None)?.collect();
        assert_eq!(dates.len(), 31);
        assert_eq!(
            dates.last(),
            Some(&Date::from_calendar_date(MAX_YEAR, Month::December, 31)?)
        );
        Ok(())
    }

    // 終了の年月が開始の年月より前の場合、エラーを返すことを確認
    #[rstest::rstest]
    #[case((2025, 1), (2024, 12))]
    #[case((MIN_YEAR, 2), (MIN_YEAR, 1))]
    fn test_dates_to_year_month_rejects_to_before_from(
        #[case] (from_year, from_month): (i32, u8),
        #[case] (to_year, to_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(from_year, from_month)?;
        let to = YearMonth::new(to_year, to_month)?;
        assert!(matches!(
            from.dates_to_year_month(Some(to)),
            Err(YearMonthError::IteratorError)
        ));
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_from_str {
    use std::str::FromStr as _;

    use super::*;

    // 年と月の下限値および上限値を表す文字列から年月を構築できることを確認
    #[rstest::rstest]
    #[case("1-12", (MIN_YEAR, 12))]
    #[case("9999-1", (MAX_YEAR, 1))]
    #[case("9999-12", (MAX_YEAR, 12))]
    fn test_from_str_accepts_boundary_values(
        #[case] s: &str,
        #[case] (year, month): (i32, u8),
    ) -> anyhow::Result<()> {
        assert_eq!(YearMonth::from_str(s)?, YearMonth::new(year, month)?);
        Ok(())
    }

    // 形式は正しいが範囲外の年または月を表す文字列を拒否することを確認
    #[rstest::rstest]
    #[case("0-01", YearMonthError::InvalidYear(0))]
    #[case("10000-01", YearMonthError::InvalidYear(10000))]
    #[case("2025-0", YearMonthError::InvalidMonth(0))]
    #[case("2025-00", YearMonthError::InvalidMonth(0))]
    #[case("2025-13", YearMonthError::InvalidMonth(13))]
    fn test_from_str_rejects_out_of_range_values(
        #[case] s: &str,
        #[case] expected: YearMonthError,
    ) {
        assert_eq!(YearMonth::from_str(s), Err(expected));
    }

    // 区切り文字がない文字列、数値に変換できない文字列および型の範囲を超える数値を拒否することを確認
    #[rstest::rstest]
    #[case("", YearMonthError::InvalidFormat("".into()))]
    #[case("2025/01", YearMonthError::InvalidFormat("2025/01".into()))]
    #[case(" 2025-01", YearMonthError::InvalidYearFormat(" 2025".into()))]
    #[case("2025-01-01", YearMonthError::InvalidMonthFormat("01-01".into()))]
    #[case("2025-256", YearMonthError::InvalidMonthFormat("256".into()))]
    #[case("2147483648-01", YearMonthError::InvalidYearFormat("2147483648".into()))]
    fn test_from_str_rejects_malformed_strings(#[case] s: &str, #[case] expected: YearMonthError) {
        assert_eq!(YearMonth::from_str(s), Err(expected));
    }
}

#[cfg(test)]
mod test_year_month_display {
    use std::str::FromStr as _;

    use super::*;

    // 文字列に変換した年月を、文字列から元の年月へ復元できることを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, 1)]
    #[case(10, 9)]
    #[case(2025, 10)]
    #[case(MAX_YEAR, 12)]
    fn test_display_round_trips_with_from_str(
        #[case] year: i32,
        #[case] month: u8,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(YearMonth::from_str(&ym.to_string())?, ym);
        Ok(())
    }

    // 年の上限値と2桁の月を、ゼロ埋めせずにそのまま出力することを確認
    #[test]
    fn test_display_formats_max_year_month() -> anyhow::Result<()> {
        assert_eq!(YearMonth::new(MAX_YEAR, 12)?.to_string(), "9999-12");
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_ord {
    use super::*;

    // 年月を年、月の順に比較し、比較結果が対称であることを確認
    #[rstest::rstest]
    #[case((2025, 1), (2025, 2), Ordering::Less)]
    #[case((2025, 2), (2025, 1), Ordering::Greater)]
    #[case((2025, 12), (2026, 1), Ordering::Less)]
    #[case((MAX_YEAR, 12), (MIN_YEAR, 1), Ordering::Greater)]
    fn test_ord_compares_year_then_month(
        #[case] (lhs_year, lhs_month): (i32, u8),
        #[case] (rhs_year, rhs_month): (i32, u8),
        #[case] expected: Ordering,
    ) -> anyhow::Result<()> {
        let lhs = YearMonth::new(lhs_year, lhs_month)?;
        let rhs = YearMonth::new(rhs_year, rhs_month)?;
        assert_eq!(lhs.cmp(&rhs), expected, "lhs:{lhs}, rhs:{rhs}");
        assert_eq!(
            lhs.partial_cmp(&rhs),
            Some(expected),
            "lhs:{lhs}, rhs:{rhs}"
        );
        assert_eq!(rhs.cmp(&lhs), expected.reverse(), "lhs:{lhs}, rhs:{rhs}");
        Ok(())
    }

    // 並べ替えた年月が時系列の順に並ぶことを確認
    #[test]
    fn test_ord_sorts_chronologically() -> anyhow::Result<()> {
        let mut actual = vec![
            YearMonth::new(2025, 1)?,
            YearMonth::new(2024, 12)?,
            YearMonth::new(2025, 10)?,
            YearMonth::new(2025, 2)?,
        ];
        actual.sort();
        let expected = vec![
            YearMonth::new(2024, 12)?,
            YearMonth::new(2025, 1)?,
            YearMonth::new(2025, 2)?,
            YearMonth::new(2025, 10)?,
        ];
        assert_eq!(actual, expected);
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_error {
    use super::*;

    // 各エラーが値を含むメッセージを出力することを確認
    #[rstest::rstest]
    #[case(YearMonthError::InvalidYear(0), "The year is invalid: 0")]
    #[case(YearMonthError::InvalidMonth(13), "The month is invalid: 13")]
    #[case(YearMonthError::InvalidFormat("2025".into()), "The string format is invalid: 2025")]
    #[case(YearMonthError::InvalidYearFormat("xx".into()), "The string format of year is invalid: xx")]
    #[case(YearMonthError::InvalidMonthFormat("yy".into()), "The string format of month is invalid: yy")]
    #[case(
        YearMonthError::OutOfYearRange(10000),
        "The year is out of range: 10000"
    )]
    #[case(
        YearMonthError::IteratorError,
        "The YearMonth specified when constructing an iterator must be greater or equal"
    )]
    fn test_error_display_message(#[case] error: YearMonthError, #[case] expected: &str) {
        assert_eq!(error.to_string(), expected);
    }
}

#[cfg(test)]
mod test_year_month_accessors {
    use super::*;

    // 年と月の下限値および上限値で、構築時の年と月を返すことを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, 1)]
    #[case(2025, 2)]
    #[case(MAX_YEAR, 12)]
    fn test_accessors_return_constructed_values(
        #[case] year: i32,
        #[case] month: u8,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(ym.year(), year);
        assert_eq!(ym.month(), month);
        Ok(())
    }
}

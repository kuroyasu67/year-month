//! 年月ライブラリ
//!
//! このクレートは[time](https://crates.io/crates/time)に依存しています。
//!
//! 年は1年から9999年まで対応しています。
//!
//! 文字列との変換は、ISO 8601の`YYYY-MM`形式に従います。
//!
//! # フィーチャー
//!
//! - `serde`: [`YearMonth`]を`"2025-02"`のような`YYYY-MM`形式の文字列として、
//!   シリアライズおよびデシリアライズできるようにします。

use std::iter::FusedIterator;

use time::{Date, Month};

/// 年月
///
/// 年は[`MIN_YEAR`]から[`MAX_YEAR`]まで、月は1から12までであることを、
/// [`YearMonth::new`]などの構築処理が保証します。
/// フィールドは非公開であるため、範囲外の値を持つ年月を直接構築できません。
///
/// 年月は、年、月の順に比較します。
///
/// ```compile_fail
/// use year_month::YearMonth;
/// let ym = YearMonth { year: 2025, month: 13 };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YearMonth {
    // 導出した比較が年、月の順になるように、年を先に宣言する
    year: i32,
    month: u8,
}

/// 年月操作エラー
///
/// 将来エラーの種類を追加できるように、`#[non_exhaustive]`を付けています。
/// クレートの外でこのエラーを`match`する場合は、ワイルドカードの腕が必要です。
/// 次の例は、すべての種類を列挙してもワイルドカードの腕がないため、コンパイルできません。
///
/// ```compile_fail
/// fn describe(error: year_month::Error) -> &'static str {
///     match error {
///         year_month::Error::InvalidYear(_) => "year",
///         year_month::Error::InvalidMonth(_) => "month",
///         year_month::Error::InvalidFormat(_) => "format",
///         year_month::Error::InvalidYearFormat(_) => "year format",
///         year_month::Error::InvalidMonthFormat(_) => "month format",
///         year_month::Error::OutOfYearRange(_) => "out of range",
///         year_month::Error::EndBeforeStart => "end before start",
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// 年が[`MIN_YEAR`]から[`MAX_YEAR`]までの範囲外です。
    #[error("the year is invalid: {0}")]
    InvalidYear(i32),
    /// 月が1から12までの範囲外です。
    #[error("the month is invalid: {0}")]
    InvalidMonth(u8),
    /// 文字列が、年と月をハイフンでつないだ形式ではありません。
    #[error("the string format is invalid: {0}")]
    InvalidFormat(String),
    /// 文字列の年の部分を数値に変換できません。
    #[error("the string format of year is invalid: {0}")]
    InvalidYearFormat(String),
    /// 文字列の月の部分を数値に変換できません。
    #[error("the string format of month is invalid: {0}")]
    InvalidMonthFormat(String),
    /// 計算した年月の年が範囲外です。
    #[error("the year is out of range: {0}")]
    OutOfYearRange(i32),
    /// 走査の終了の年月が、開始の年月より前です。
    #[error("the end year-month is before the start year-month")]
    EndBeforeStart,
}

/// 年月操作結果
pub type Result<T> = std::result::Result<T, Error>;

/// 年の最小値
pub const MIN_YEAR: i32 = 1;
/// 年の最大値
pub const MAX_YEAR: i32 = 9999;

/// 1年の月数
const MONTHS_PER_YEAR: u8 = 12;

/// 年度が始まる月
///
/// 日本の官公庁、学校および多くの企業と同じく、年度は4月に始まり翌年の3月に終わる。
const FISCAL_YEAR_START_MONTH: u8 = 4;

impl YearMonth {
    /// 表現できる最小の年月である1年1月
    ///
    /// ```
    /// use year_month::YearMonth;
    ///
    /// assert_eq!(YearMonth::MIN, YearMonth::new(1, 1)?);
    /// # Ok::<(), year_month::Error>(())
    /// ```
    pub const MIN: Self = Self {
        year: MIN_YEAR,
        month: 1,
    };

    /// 表現できる最大の年月である9999年12月
    ///
    /// ```
    /// use year_month::YearMonth;
    ///
    /// assert_eq!(YearMonth::MAX, YearMonth::new(9999, 12)?);
    /// # Ok::<(), year_month::Error>(())
    /// ```
    pub const MAX: Self = Self {
        year: MAX_YEAR,
        month: MONTHS_PER_YEAR,
    };

    /// 年と月から年月を構築します。
    ///
    /// 月は1から12までの数値で指定します。
    ///
    /// # Errors
    ///
    /// - 年が[`MIN_YEAR`]から[`MAX_YEAR`]までの範囲外の場合は、[`Error::InvalidYear`]を返します。
    /// - 月が1から12までの範囲外の場合は、[`Error::InvalidMonth`]を返します。
    ///
    /// 年と月の両方が範囲外の場合は、[`Error::InvalidYear`]を返します。
    ///
    /// ```
    /// use year_month::{self, YearMonth};
    ///
    /// let ym = YearMonth::new(2025, 2)?;
    /// assert_eq!(ym.year(), 2025);
    /// assert_eq!(ym.month(), 2);
    /// assert_eq!(YearMonth::new(0, 1), Err(year_month::Error::InvalidYear(0)));
    /// assert_eq!(YearMonth::new(1, 13), Err(year_month::Error::InvalidMonth(13)));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    pub fn new(year: i32, month: u8) -> Result<Self> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
            return Err(Error::InvalidYear(year));
        }
        if !(1..=MONTHS_PER_YEAR).contains(&month) {
            return Err(Error::InvalidMonth(month));
        }
        Ok(Self { year, month })
    }

    /// 年と[`time::Month`]から年月を構築します。
    ///
    /// # Errors
    ///
    /// 年が[`MIN_YEAR`]から[`MAX_YEAR`]までの範囲外の場合は、[`Error::InvalidYear`]を返します。
    ///
    /// ```
    /// use time::Month;
    /// use year_month::{self, YearMonth};
    ///
    /// let ym = YearMonth::from_time_month(2025, Month::February)?;
    /// assert_eq!(ym, YearMonth::new(2025, 2)?);
    /// let result = YearMonth::from_time_month(0, Month::January);
    /// assert_eq!(result, Err(year_month::Error::InvalidYear(0)));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    pub fn from_time_month(year: i32, month: Month) -> Result<Self> {
        Self::new(year, u8::from(month))
    }

    /// 年を返します。
    ///
    /// ```
    /// use year_month::YearMonth;
    ///
    /// let ym = YearMonth::new(2025, 2)?;
    /// assert_eq!(ym.year(), 2025);
    /// # Ok::<(), year_month::Error>(())
    /// ```
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// 月を1から12までの数値で返します。
    ///
    /// ```
    /// use year_month::YearMonth;
    ///
    /// let ym = YearMonth::new(2025, 2)?;
    /// assert_eq!(ym.month(), 2);
    /// # Ok::<(), year_month::Error>(())
    /// ```
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// 月を[`time::Month`]で返します。
    ///
    /// # Panics
    ///
    /// パニックしません。構築処理が年と月を有効な範囲に制限しているため、内部の変換は失敗しません。
    ///
    /// ```
    /// use time::Month;
    /// use year_month::YearMonth;
    ///
    /// let ym = YearMonth::new(2025, 2)?;
    /// assert_eq!(ym.time_month(), Month::February);
    /// # Ok::<(), year_month::Error>(())
    /// ```
    #[must_use]
    pub fn time_month(self) -> Month {
        // 構築処理が月を1から12に制限しているため、変換は失敗しない
        Month::try_from(self.month).expect("month is always between 1 and 12")
    }

    /// 次の年月を返します。
    ///
    /// [`YearMonth::add_months`]に1を渡した場合と同じ結果を返します。
    ///
    /// # Errors
    ///
    /// 9999年12月の次の年月を求めた場合は、[`Error::OutOfYearRange`]を返します。
    ///
    /// ```
    /// use year_month::{self, YearMonth};
    ///
    /// assert_eq!(YearMonth::new(2025, 2)?.next_month()?, YearMonth::new(2025, 3)?);
    /// assert_eq!(YearMonth::new(2025, 12)?.next_month()?, YearMonth::new(2026, 1)?);
    /// assert_eq!(YearMonth::MAX.next_month(), Err(year_month::Error::OutOfYearRange(10000)));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    pub fn next_month(self) -> Result<Self> {
        self.add_months(1)
    }

    /// 前の年月を返します。
    ///
    /// [`YearMonth::add_months`]に-1を渡した場合と同じ結果を返します。
    ///
    /// # Errors
    ///
    /// 1年1月の前の年月を求めた場合は、[`Error::OutOfYearRange`]を返します。
    ///
    /// ```
    /// use year_month::{self, YearMonth};
    ///
    /// assert_eq!(YearMonth::new(2025, 2)?.previous_month()?, YearMonth::new(2025, 1)?);
    /// assert_eq!(YearMonth::new(2025, 1)?.previous_month()?, YearMonth::new(2024, 12)?);
    /// assert_eq!(YearMonth::MIN.previous_month(), Err(year_month::Error::OutOfYearRange(0)));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    pub fn previous_month(self) -> Result<Self> {
        self.add_months(-1)
    }

    /// 指定した月数だけ移動した年月を返します。
    ///
    /// `months`が正の場合は後の年月、負の場合は前の年月、0の場合は同じ年月を返します。
    /// [`YearMonth::months_until`]の戻り値を渡すと、その引数に渡した年月が求まります。
    ///
    /// # Errors
    ///
    /// 結果が1年1月より前、または9999年12月より後になる場合は、
    /// 結果の年を持つ[`Error::OutOfYearRange`]を返します。
    ///
    /// ```
    /// use year_month::{self, YearMonth};
    ///
    /// let ym = YearMonth::new(2025, 11)?;
    /// assert_eq!(ym.add_months(3)?, YearMonth::new(2026, 2)?);
    /// assert_eq!(ym.add_months(-11)?, YearMonth::new(2024, 12)?);
    /// assert_eq!(YearMonth::MAX.add_months(1), Err(year_month::Error::OutOfYearRange(10000)));
    /// assert_eq!(YearMonth::MIN.add_months(-1), Err(year_month::Error::OutOfYearRange(0)));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    pub fn add_months(self, months: i32) -> Result<Self> {
        Self::from_month_index(self.month_index() + i64::from(months))
    }

    /// 年月が属する年度を返します。
    ///
    /// 年度は4月に始まり翌年の3月に終わり、始まりの年で呼びます。
    /// したがって、1月から3月までの年月は前の年の年度に属します。
    /// 1年1月から3月までの年月は、0年度に属します。
    ///
    /// ```
    /// use year_month::YearMonth;
    ///
    /// assert_eq!(YearMonth::new(2025, 3)?.fiscal_year(), 2024);
    /// assert_eq!(YearMonth::new(2025, 4)?.fiscal_year(), 2025);
    /// assert_eq!(YearMonth::new(2026, 3)?.fiscal_year(), 2025);
    /// # Ok::<(), year_month::Error>(())
    /// ```
    #[must_use]
    pub const fn fiscal_year(self) -> i32 {
        if self.month < FISCAL_YEAR_START_MONTH {
            self.year - 1
        } else {
            self.year
        }
    }

    /// 年月が属する年度の最初の年月である4月を返します。
    ///
    /// # Errors
    ///
    /// 1年1月から3月までの年月は0年度に属し、その最初の年月である0年4月を表せないため、
    /// [`Error::OutOfYearRange`]を返します。
    ///
    /// ```
    /// use year_month::{self, YearMonth};
    ///
    /// let ym = YearMonth::new(2026, 1)?;
    /// assert_eq!(ym.fiscal_year_start()?, YearMonth::new(2025, 4)?);
    /// let ym = YearMonth::new(1, 3)?;
    /// assert_eq!(ym.fiscal_year_start(), Err(year_month::Error::OutOfYearRange(0)));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    pub fn fiscal_year_start(self) -> Result<Self> {
        self.add_months(-self.months_since_fiscal_year_start())
    }

    /// 年月が属する年度の最後の年月である翌年の3月を返します。
    ///
    /// # Errors
    ///
    /// 9999年4月から12月までの年月は9999年度に属し、その最後の年月である10000年3月を表せないため、
    /// [`Error::OutOfYearRange`]を返します。
    ///
    /// ```
    /// use year_month::{self, YearMonth};
    ///
    /// let ym = YearMonth::new(2025, 4)?;
    /// assert_eq!(ym.fiscal_year_end()?, YearMonth::new(2026, 3)?);
    /// let ym = YearMonth::new(9999, 4)?;
    /// assert_eq!(ym.fiscal_year_end(), Err(year_month::Error::OutOfYearRange(10000)));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    pub fn fiscal_year_end(self) -> Result<Self> {
        let months_until_end =
            i32::from(MONTHS_PER_YEAR) - 1 - self.months_since_fiscal_year_start();
        self.add_months(months_until_end)
    }

    /// 年月が属する年度の4月から翌年の3月までの12か月を走査するイテレーターを返します。
    ///
    /// # Errors
    ///
    /// 年度の最初または最後の年月を表せない場合は、[`Error::OutOfYearRange`]を返します。
    /// 対象は、1年1月から3月までの年月と、9999年4月から12月までの年月です。
    ///
    /// ```
    /// use year_month::YearMonth;
    ///
    /// let ym = YearMonth::new(2025, 10)?;
    /// let months: Vec<YearMonth> = ym.fiscal_year_months()?.collect();
    /// assert_eq!(months.len(), 12);
    /// assert_eq!(months.first(), Some(&YearMonth::new(2025, 4)?));
    /// assert_eq!(months.last(), Some(&YearMonth::new(2026, 3)?));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    pub fn fiscal_year_months(self) -> Result<Months> {
        Ok(Months::new(
            self.fiscal_year_start()?,
            self.fiscal_year_end()?,
        ))
    }

    /// 年度の最初の月である4月から、この年月までの月数を返します。
    ///
    /// 4月なら0、翌年の3月なら11を返します。
    fn months_since_fiscal_year_start(self) -> i32 {
        i32::from((self.month + MONTHS_PER_YEAR - FISCAL_YEAR_START_MONTH) % MONTHS_PER_YEAR)
    }

    /// この年月から指定した年月までの月数を返します。
    ///
    /// `other`がこの年月より後の場合は正の値、前の場合は負の値、同じ場合は0を返します。
    /// 戻り値を[`YearMonth::add_months`]に渡すと、`other`が求まります。
    /// 両端の年月を含めて数える場合は、戻り値に1を加えます。
    ///
    /// # Panics
    ///
    /// パニックしません。構築処理が年と月を有効な範囲に制限しているため、内部の変換は失敗しません。
    ///
    /// ```
    /// use year_month::YearMonth;
    ///
    /// let from = YearMonth::new(2025, 1)?;
    /// let to = YearMonth::new(2025, 3)?;
    /// assert_eq!(from.months_until(to), 2);
    /// assert_eq!(to.months_until(from), -2);
    /// assert_eq!(from.months_until(from), 0);
    /// # Ok::<(), year_month::Error>(())
    /// ```
    #[must_use]
    pub fn months_until(self, other: YearMonth) -> i32 {
        // 年月は1年1月から9999年12月までに限られ、差の絶対値は119,987以下であるため、
        // i32への変換は失敗しない
        i32::try_from(other.month_index() - self.month_index())
            .expect("difference between valid year months always fits in i32")
    }

    /// 西暦0年1月を0として数えた月数を返します。
    fn month_index(self) -> i64 {
        i64::from(self.year) * i64::from(MONTHS_PER_YEAR) + i64::from(self.month) - 1
    }

    /// 西暦0年1月を0として数えた月数から年月を構築します。
    ///
    /// 年が範囲外の場合は、その年を持つ[`Error::OutOfYearRange`]を返します。
    fn from_month_index(index: i64) -> Result<Self> {
        // 月数は年月の月数にi32の値を加算したものであり、
        // 年の絶対値は約1.8億に収まるため、i32への変換は失敗しない
        let year = i32::try_from(index.div_euclid(i64::from(MONTHS_PER_YEAR)))
            .expect("year derived from month index always fits in i32");
        // 剰余は0から11であるため、u8への変換は失敗しない
        let month = u8::try_from(index.rem_euclid(i64::from(MONTHS_PER_YEAR)) + 1)
            .expect("month derived from month index is always between 1 and 12");
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
            return Err(Error::OutOfYearRange(year));
        }
        Ok(Self { year, month })
    }

    /// 年月の日数を返します。
    ///
    /// うるう年の2月は29を返します。
    ///
    /// ```
    /// use year_month::YearMonth;
    ///
    /// assert_eq!(YearMonth::new(2025, 2)?.days_in_month(), 28);
    /// assert_eq!(YearMonth::new(2024, 2)?.days_in_month(), 29);
    /// # Ok::<(), year_month::Error>(())
    /// ```
    #[must_use]
    pub fn days_in_month(self) -> u8 {
        self.time_month().length(self.year)
    }

    /// この年月から`to`までを、1か月ずつ走査するイテレーターを返します。
    ///
    /// この年月と`to`を含みます。
    ///
    /// # Errors
    ///
    /// `to`がこの年月より前の場合は、[`Error::EndBeforeStart`]を返します。
    ///
    /// ```
    /// use year_month::{self, YearMonth};
    ///
    /// let from = YearMonth::new(2025, 12)?;
    /// let to = YearMonth::new(2026, 2)?;
    /// let months: Vec<YearMonth> = from.months_to(to)?.collect();
    /// assert_eq!(
    ///     months,
    ///     [YearMonth::new(2025, 12)?, YearMonth::new(2026, 1)?, YearMonth::new(2026, 2)?]
    /// );
    ///
    /// let result = to.months_to(from);
    /// assert!(matches!(result, Err(year_month::Error::EndBeforeStart)));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    pub fn months_to(self, to: YearMonth) -> Result<Months> {
        if to < self {
            return Err(Error::EndBeforeStart);
        }
        Ok(Months::new(self, to))
    }

    /// この年月から[`YearMonth::MAX`]までを、1か月ずつ走査するイテレーターを返します。
    ///
    /// この年月と[`YearMonth::MAX`]を含みます。
    ///
    /// ```
    /// use year_month::YearMonth;
    ///
    /// let from = YearMonth::new(9999, 11)?;
    /// let months: Vec<YearMonth> = from.months_to_max().collect();
    /// assert_eq!(months, [YearMonth::new(9999, 11)?, YearMonth::MAX]);
    /// # Ok::<(), year_month::Error>(())
    /// ```
    #[must_use]
    pub fn months_to_max(self) -> Months {
        Months::new(self, Self::MAX)
    }

    /// 年月の最初の日付を返します。
    ///
    /// # Panics
    ///
    /// パニックしません。構築処理が年と月を有効な範囲に制限しているため、内部の変換は失敗しません。
    ///
    /// ```
    /// use time::macros::date;
    /// use year_month::YearMonth;
    ///
    /// let ym = YearMonth::new(2025, 2)?;
    /// assert_eq!(ym.first_day(), date!(2025 - 02 - 01));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    #[must_use]
    pub fn first_day(self) -> Date {
        // 構築処理が年と月を有効な範囲に制限しているため、各月の1日は必ず存在する
        Date::from_calendar_date(self.year, self.time_month(), 1)
            .expect("the first day of a valid year and month always exists")
    }

    /// 年月の最後の日付を返します。
    ///
    /// # Panics
    ///
    /// パニックしません。構築処理が年と月を有効な範囲に制限しているため、内部の変換は失敗しません。
    ///
    /// ```
    /// use time::macros::date;
    /// use year_month::YearMonth;
    ///
    /// let ym = YearMonth::new(2025, 2)?;
    /// assert_eq!(ym.last_day(), date!(2025 - 02 - 28));
    /// let ym = YearMonth::new(2024, 2)?;
    /// assert_eq!(ym.last_day(), date!(2024 - 02 - 29));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    #[must_use]
    pub fn last_day(self) -> Date {
        let days = self.days_in_month();
        // 日数は年と月から求めた値であるため、その月の末日は必ず存在する
        Date::from_calendar_date(self.year, self.time_month(), days)
            .expect("the last day of a valid year and month always exists")
    }

    /// 年月が日付を含むかどうかを返します。
    ///
    /// 日付の年と月の両方が、この年月と一致する場合に`true`を返します。
    ///
    /// ```
    /// use time::macros::date;
    /// use year_month::YearMonth;
    ///
    /// let ym = YearMonth::new(2025, 2)?;
    /// assert!(ym.contains(date!(2025 - 02 - 01)));
    /// assert!(ym.contains(date!(2025 - 02 - 28)));
    /// assert!(!ym.contains(date!(2025 - 01 - 31)));
    /// assert!(!ym.contains(date!(2025 - 03 - 01)));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    #[must_use]
    pub fn contains(self, date: Date) -> bool {
        self.year == date.year() && self.month == u8::from(date.month())
    }

    /// 年月の最初の日付から最後の日付までを、1日ずつ走査するイテレーターを返します。
    ///
    /// ```
    /// use time::macros::date;
    /// use year_month::YearMonth;
    ///
    /// let ym = YearMonth::new(2025, 2)?;
    /// let dates: Vec<_> = ym.dates().collect();
    /// assert_eq!(dates.len(), 28);
    /// assert_eq!(dates.first(), Some(&date!(2025 - 02 - 01)));
    /// assert_eq!(dates.last(), Some(&date!(2025 - 02 - 28)));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    #[must_use]
    pub fn dates(self) -> Dates {
        Dates::new(self.first_day(), self.last_day())
    }

    /// この年月の最初の日付から、`to`の最後の日付までを、1日ずつ走査するイテレーターを返します。
    ///
    /// # Errors
    ///
    /// `to`がこの年月より前の場合は、[`Error::EndBeforeStart`]を返します。
    ///
    /// ```
    /// use time::macros::date;
    /// use year_month::{self, YearMonth};
    ///
    /// let from = YearMonth::new(2025, 2)?;
    /// let to = YearMonth::new(2025, 3)?;
    /// let dates: Vec<_> = from.dates_to(to)?.collect();
    /// assert_eq!(dates.len(), 59);
    /// assert_eq!(dates.first(), Some(&date!(2025 - 02 - 01)));
    /// assert_eq!(dates.last(), Some(&date!(2025 - 03 - 31)));
    ///
    /// let result = to.dates_to(from);
    /// assert!(matches!(result, Err(year_month::Error::EndBeforeStart)));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    pub fn dates_to(self, to: YearMonth) -> Result<Dates> {
        if to < self {
            return Err(Error::EndBeforeStart);
        }
        Ok(Dates::new(self.first_day(), to.last_day()))
    }

    /// この年月の最初の日付から、[`YearMonth::MAX`]の最後の日付である9999年12月31日までを、
    /// 1日ずつ走査するイテレーターを返します。
    ///
    /// ```
    /// use time::macros::date;
    /// use year_month::YearMonth;
    ///
    /// let from = YearMonth::new(9999, 12)?;
    /// let dates: Vec<_> = from.dates_to_max().collect();
    /// assert_eq!(dates.len(), 31);
    /// assert_eq!(dates.last(), Some(&date!(9999 - 12 - 31)));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    #[must_use]
    pub fn dates_to_max(self) -> Dates {
        Dates::new(self.first_day(), Self::MAX.last_day())
    }
}

impl std::str::FromStr for YearMonth {
    type Err = Error;

    /// ISO 8601の`YYYY-MM`形式の文字列から年月を構築します。
    ///
    /// 年は4桁、月は2桁のASCII数字で、ハイフンでつないだ文字列だけを受け付けます。
    ///
    /// # Errors
    ///
    /// - ハイフンがない場合は、[`Error::InvalidFormat`]を返します。
    /// - 年の部分が4桁の数字でない場合は、[`Error::InvalidYearFormat`]を返します。
    /// - 月の部分が2桁の数字でない場合は、[`Error::InvalidMonthFormat`]を返します。
    /// - 年または月の値が範囲外の場合は、[`Error::InvalidYear`]または[`Error::InvalidMonth`]を返します。
    ///
    /// ```
    /// use std::str::FromStr as _;
    /// use year_month::{self, YearMonth};
    ///
    /// assert_eq!(YearMonth::from_str("2025-02")?, YearMonth::new(2025, 2)?);
    /// assert_eq!(YearMonth::from_str("0001-02")?, YearMonth::new(1, 2)?);
    /// let result = YearMonth::from_str("2025-2");
    /// assert_eq!(result, Err(year_month::Error::InvalidMonthFormat("2".into())));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    fn from_str(s: &str) -> Result<Self> {
        let (year, month) = s
            .split_once('-')
            .ok_or_else(|| Error::InvalidFormat(s.into()))?;
        let year = parse_fixed_digits::<i32>(year, YEAR_DIGITS)
            .ok_or_else(|| Error::InvalidYearFormat(year.into()))?;
        let month = parse_fixed_digits::<u8>(month, MONTH_DIGITS)
            .ok_or_else(|| Error::InvalidMonthFormat(month.into()))?;
        Self::new(year, month)
    }
}

/// ISO 8601の年月の表記における年の桁数
const YEAR_DIGITS: usize = 4;
/// ISO 8601の年月の表記における月の桁数
const MONTH_DIGITS: usize = 2;

/// 指定した桁数のASCII数字だけからなる文字列を数値に変換します。
///
/// 桁数が異なる場合、または符号や空白などの数字以外の文字を含む場合は`None`を返します。
fn parse_fixed_digits<T: std::str::FromStr>(s: &str, digits: usize) -> Option<T> {
    if s.len() != digits || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

impl TryFrom<Date> for YearMonth {
    type Error = Error;

    /// 日付から、その日付を含む年月を構築します。
    ///
    /// # Errors
    ///
    /// 日付の年が[`MIN_YEAR`]から[`MAX_YEAR`]までの範囲外の場合は、
    /// [`Error::InvalidYear`]を返します。
    ///
    /// ```
    /// use time::macros::date;
    /// use year_month::{self, YearMonth};
    ///
    /// let ym = YearMonth::try_from(date!(2025 - 02 - 15))?;
    /// assert_eq!(ym, YearMonth::new(2025, 2)?);
    /// let result = YearMonth::try_from(date!(0000 - 12 - 31));
    /// assert_eq!(result, Err(year_month::Error::InvalidYear(0)));
    /// # Ok::<(), year_month::Error>(())
    /// ```
    fn try_from(date: Date) -> Result<Self> {
        Self::from_time_month(date.year(), date.month())
    }
}

impl std::fmt::Display for YearMonth {
    /// ISO 8601の`YYYY-MM`形式で出力します。
    ///
    /// 年を4桁、月を2桁にゼロ埋めします。
    ///
    /// ```
    /// use year_month::YearMonth;
    ///
    /// assert_eq!(YearMonth::new(2025, 2)?.to_string(), "2025-02");
    /// assert_eq!(YearMonth::new(1, 2)?.to_string(), "0001-02");
    /// # Ok::<(), year_month::Error>(())
    /// ```
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

#[cfg(feature = "serde")]
mod serde_impl {
    use std::fmt;
    use std::str::FromStr as _;

    use serde::de::{self, Visitor};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use super::YearMonth;

    impl Serialize for YearMonth {
        /// `YYYY-MM`形式の文字列としてシリアライズします。
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            serializer.collect_str(self)
        }
    }

    impl<'de> Deserialize<'de> for YearMonth {
        /// `YYYY-MM`形式の文字列からデシリアライズします。
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            deserializer.deserialize_str(YearMonthVisitor)
        }
    }

    struct YearMonthVisitor;

    impl Visitor<'_> for YearMonthVisitor {
        type Value = YearMonth;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a year-month string in the YYYY-MM format")
        }

        fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
            YearMonth::from_str(v).map_err(E::custom)
        }
    }
}

/// 年月を1か月ずつ走査するイテレーター
///
/// [`YearMonth::months_to`]、[`YearMonth::months_to_max`]および[`YearMonth::fiscal_year_months`]が返します。
/// 開始と終了の年月を含めて走査します。
/// [`DoubleEndedIterator`]を実装しているため、[`Iterator::rev`]で逆順にも走査できます。
#[derive(Debug, Clone)]
pub struct Months {
    /// 次に先頭から返す年月の月数
    front: i64,
    /// 次に末尾から返す年月の月数
    back: i64,
}

impl Months {
    fn new(begin: YearMonth, end: YearMonth) -> Self {
        Self {
            front: begin.month_index(),
            back: end.month_index(),
        }
    }

    fn year_month_at(index: i64) -> YearMonth {
        // 月数は構築時に受け取った2つの有効な年月の間にあるため、年月への変換は失敗しない
        YearMonth::from_month_index(index)
            .expect("index between two valid year months is always valid")
    }
}

impl Iterator for Months {
    type Item = YearMonth;

    fn next(&mut self) -> Option<Self::Item> {
        if self.back < self.front {
            return None;
        }
        let ym = Self::year_month_at(self.front);
        self.front += 1;
        Some(ym)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = remaining_len(self.front, self.back);
        (len, Some(len))
    }
}

impl DoubleEndedIterator for Months {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.back < self.front {
            return None;
        }
        let ym = Self::year_month_at(self.back);
        self.back -= 1;
        Some(ym)
    }
}

impl ExactSizeIterator for Months {}

impl FusedIterator for Months {}

/// 日付を1日ずつ走査するイテレーター
///
/// [`YearMonth::dates`]、[`YearMonth::dates_to`]および[`YearMonth::dates_to_max`]が返します。
/// 開始と終了の日付を含めて走査します。
/// [`DoubleEndedIterator`]を実装しているため、[`Iterator::rev`]で逆順にも走査できます。
#[derive(Debug, Clone)]
pub struct Dates {
    /// 次に先頭から返す日付のユリウス日
    front: i32,
    /// 次に末尾から返す日付のユリウス日
    back: i32,
}

impl Dates {
    fn new(begin: Date, end: Date) -> Self {
        Self {
            front: begin.to_julian_day(),
            back: end.to_julian_day(),
        }
    }

    fn date_at(julian_day: i32) -> Date {
        // ユリウス日は構築時に受け取った2つの有効な日付の間にあるため、日付への変換は失敗しない
        Date::from_julian_day(julian_day)
            .expect("julian day between two valid dates is always valid")
    }
}

impl Iterator for Dates {
    type Item = Date;

    fn next(&mut self) -> Option<Self::Item> {
        if self.back < self.front {
            return None;
        }
        let date = Self::date_at(self.front);
        self.front += 1;
        Some(date)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = remaining_len(i64::from(self.front), i64::from(self.back));
        (len, Some(len))
    }
}

impl DoubleEndedIterator for Dates {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.back < self.front {
            return None;
        }
        let date = Self::date_at(self.back);
        self.back -= 1;
        Some(date)
    }
}

impl ExactSizeIterator for Dates {}

impl FusedIterator for Dates {}

/// 先頭と末尾の位置から、イテレーターに残っている要素数を返します。
///
/// 末尾が先頭より前にある場合は、走査を終えているため0を返します。
fn remaining_len(front: i64, back: i64) -> usize {
    if back < front {
        return 0;
    }
    // 要素数は年月で最大119,988、日付で最大3,652,059であり、
    // 32ビット以上の環境ではusizeに収まる
    usize::try_from(back - front + 1)
        .expect("remaining length always fits in usize on 32-bit or wider targets")
}

#[cfg(test)]
mod test_year_month_new {
    use super::*;

    // 年と月の下限値、上限値およびその内側の値で年月を構築できることを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, 1)]
    #[case(MIN_YEAR, 12)]
    #[case(2025, 2)]
    #[case(9998, 12)]
    #[case(MAX_YEAR, 1)]
    #[case(MAX_YEAR, 12)]
    fn test_new_accepts_valid_values(#[case] year: i32, #[case] month: u8) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!((ym.year(), ym.month()), (year, month));
        Ok(())
    }

    // 型の極値を含む範囲外の年と月を拒否し、年と月の両方が不正な場合は年のエラーを返すことを確認
    #[rstest::rstest]
    #[case(i32::MIN, 1, Error::InvalidYear(i32::MIN))]
    #[case(-1, 1, Error::InvalidYear(-1))]
    #[case(0, 12, Error::InvalidYear(0))]
    #[case(10000, 1, Error::InvalidYear(10000))]
    #[case(i32::MAX, 1, Error::InvalidYear(i32::MAX))]
    #[case(2025, 0, Error::InvalidMonth(0))]
    #[case(2025, 13, Error::InvalidMonth(13))]
    #[case(2025, u8::MAX, Error::InvalidMonth(u8::MAX))]
    #[case(0, 0, Error::InvalidYear(0))]
    #[case(10000, 13, Error::InvalidYear(10000))]
    fn test_new_rejects_out_of_range_values(
        #[case] year: i32,
        #[case] month: u8,
        #[case] expected: Error,
    ) {
        assert_eq!(YearMonth::new(year, month), Err(expected));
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

    // 年と月を返すメソッドを、定数の初期化で評価できることを確認
    #[test]
    fn test_accessors_are_evaluable_in_const_context() {
        const MAX_YEAR_MONTH_YEAR: i32 = YearMonth::MAX.year();
        const MAX_YEAR_MONTH_MONTH: u8 = YearMonth::MAX.month();
        assert_eq!(MAX_YEAR_MONTH_YEAR, MAX_YEAR);
        assert_eq!(MAX_YEAR_MONTH_MONTH, 12);
    }
}

#[cfg(test)]
mod test_year_month_next_month {
    use super::*;

    // 同じ年の中、年をまたぐ場合および上限の付近で、次の年月を返すことを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 1), (MIN_YEAR, 2))]
    #[case((MIN_YEAR, 12), (2, 1))]
    #[case((2025, 2), (2025, 3))]
    #[case((2025, 12), (2026, 1))]
    #[case((9998, 12), (MAX_YEAR, 1))]
    #[case((MAX_YEAR, 11), (MAX_YEAR, 12))]
    fn test_next_month_returns_following_year_month(
        #[case] (year, month): (i32, u8),
        #[case] (expected_year, expected_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(
            ym.next_month()?,
            YearMonth::new(expected_year, expected_month)?
        );
        Ok(())
    }

    // 年月の上限で次の年月を求めると、範囲外のエラーを返すことを確認
    #[test]
    fn test_next_month_rejects_max_year_month() {
        assert_eq!(
            YearMonth::MAX.next_month(),
            Err(Error::OutOfYearRange(10000))
        );
    }
}

#[cfg(test)]
mod test_year_month_previous_month {
    use super::*;

    // 同じ年の中、年をまたぐ場合および下限と上限の付近で、前の年月を返すことを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 2), (MIN_YEAR, 1))]
    #[case((MIN_YEAR, 12), (MIN_YEAR, 11))]
    #[case((2, 1), (MIN_YEAR, 12))]
    #[case((2025, 1), (2024, 12))]
    #[case((2025, 2), (2025, 1))]
    #[case((MAX_YEAR, 1), (9998, 12))]
    #[case((MAX_YEAR, 12), (MAX_YEAR, 11))]
    fn test_previous_month_returns_preceding_year_month(
        #[case] (year, month): (i32, u8),
        #[case] (expected_year, expected_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(
            ym.previous_month()?,
            YearMonth::new(expected_year, expected_month)?
        );
        Ok(())
    }

    // 年月の下限で前の年月を求めると、範囲外のエラーを返すことを確認
    #[test]
    fn test_previous_month_rejects_min_year_month() {
        assert_eq!(
            YearMonth::MIN.previous_month(),
            Err(Error::OutOfYearRange(0))
        );
    }

    // 次の年月の前の年月が元の年月に戻ることを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, 1)]
    #[case(2025, 12)]
    #[case(MAX_YEAR, 11)]
    fn test_previous_month_of_next_month_is_identity(
        #[case] year: i32,
        #[case] month: u8,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(ym.next_month()?.previous_month()?, ym);
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_days_in_month {
    use super::*;

    // うるう年でない年で、各月の日数を返すことを確認
    #[rstest::rstest]
    #[case(1, 31)]
    #[case(2, 28)]
    #[case(3, 31)]
    #[case(4, 30)]
    #[case(5, 31)]
    #[case(6, 30)]
    #[case(7, 31)]
    #[case(8, 31)]
    #[case(9, 30)]
    #[case(10, 31)]
    #[case(11, 30)]
    #[case(12, 31)]
    fn test_days_in_month_per_month(#[case] month: u8, #[case] expected: u8) -> anyhow::Result<()> {
        assert_eq!(YearMonth::new(2025, month)?.days_in_month(), expected);
        Ok(())
    }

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
    fn test_days_in_month_follows_leap_year_rule(
        #[case] year: i32,
        #[case] expected: u8,
    ) -> anyhow::Result<()> {
        assert_eq!(YearMonth::new(year, 2)?.days_in_month(), expected);
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_months_to {
    use super::*;

    fn year_months(values: &[(i32, u8)]) -> anyhow::Result<Vec<YearMonth>> {
        let result: Result<Vec<YearMonth>> = values
            .iter()
            .map(|&(year, month)| YearMonth::new(year, month))
            .collect();
        Ok(result?)
    }

    // 開始から終了までの年月を過不足なく返すことを確認
    #[rstest::rstest]
    #[case((2025, 1), (2025, 1), vec![(2025, 1)])]
    #[case((2025, 1), (2025, 2), vec![(2025, 1), (2025, 2)])]
    #[case((2024, 12), (2025, 1), vec![(2024, 12), (2025, 1)])]
    #[case((MAX_YEAR, 12), (MAX_YEAR, 12), vec![(MAX_YEAR, 12)])]
    fn test_months_to_yields_exact_range(
        #[case] (from_year, from_month): (i32, u8),
        #[case] (to_year, to_month): (i32, u8),
        #[case] expected: Vec<(i32, u8)>,
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(from_year, from_month)?;
        let to = YearMonth::new(to_year, to_month)?;
        let actual: Vec<YearMonth> = from.months_to(to)?.collect();
        assert_eq!(actual, year_months(&expected)?);
        Ok(())
    }

    // 2年分を走査した場合、24個の年月を昇順に返すことを確認
    #[test]
    fn test_months_to_yields_all_months_over_two_years() -> anyhow::Result<()> {
        let from = YearMonth::new(2024, 1)?;
        let to = YearMonth::new(2025, 12)?;
        let actual: Vec<YearMonth> = from.months_to(to)?.collect();
        assert_eq!(actual.len(), 24);
        assert_eq!(actual.first(), Some(&from));
        assert_eq!(actual.last(), Some(&to));
        assert!(actual.windows(2).all(|pair| pair[0] < pair[1]));
        Ok(())
    }

    // 走査を終えたイテレーターが、その後もNoneを返し続けることを確認
    #[test]
    fn test_months_to_keeps_returning_none_after_exhausted() -> anyhow::Result<()> {
        let from = YearMonth::new(2025, 1)?;
        let mut iter = from.months_to(from)?;
        assert_eq!(iter.next(), Some(from));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
        Ok(())
    }

    // 終了の年月が開始の年月より前の場合、エラーを返すことを確認
    #[rstest::rstest]
    #[case((2025, 2), (2025, 1))]
    #[case((2025, 1), (2024, 12))]
    #[case((2025, 1), (2024, 1))]
    #[case((MIN_YEAR, 2), (MIN_YEAR, 1))]
    fn test_months_to_rejects_end_before_start(
        #[case] (from_year, from_month): (i32, u8),
        #[case] (to_year, to_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(from_year, from_month)?;
        let to = YearMonth::new(to_year, to_month)?;
        assert!(matches!(from.months_to(to), Err(Error::EndBeforeStart)));
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_months_to_max {
    use super::*;

    // 9999年12月まで走査して終了することを確認
    #[rstest::rstest]
    #[case((MAX_YEAR, 11), &[11, 12])]
    #[case((MAX_YEAR, 12), &[12])]
    fn test_months_to_max_yields_until_max(
        #[case] (year, month): (i32, u8),
        #[case] expected_months: &[u8],
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(year, month)?;
        let actual: Vec<YearMonth> = from.months_to_max().collect();
        let expected: Result<Vec<YearMonth>> = expected_months
            .iter()
            .map(|&m| YearMonth::new(MAX_YEAR, m))
            .collect();
        assert_eq!(actual, expected?);
        Ok(())
    }

    // 最小の年月から走査した場合、構築できるすべての年月を返すことを確認
    #[test]
    fn test_months_to_max_yields_all_months_from_min() {
        let mut iter = YearMonth::MIN.months_to_max();
        assert_eq!(iter.len(), 9999 * 12);
        assert_eq!(iter.next(), Some(YearMonth::MIN));
        assert_eq!(iter.next_back(), Some(YearMonth::MAX));
    }
}

#[cfg(test)]
mod test_year_month_first_day {
    use super::*;

    // 年の下限、通常の年および年の上限で、年月の最初の日付を返すことを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 1), (MIN_YEAR, Month::January))]
    #[case((2025, 2), (2025, Month::February))]
    #[case((2025, 12), (2025, Month::December))]
    #[case((MAX_YEAR, 12), (MAX_YEAR, Month::December))]
    fn test_first_day_returns_first_date(
        #[case] (year, month): (i32, u8),
        #[case] (expected_year, expected_month): (i32, Month),
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        let expected = Date::from_calendar_date(expected_year, expected_month, 1)?;
        assert_eq!(ym.first_day(), expected);
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_last_day {
    use super::*;

    // 28日、29日、30日および31日の月と、年の下限および上限で、年月の最後の日付を返すことを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 1), (MIN_YEAR, Month::January, 31))]
    #[case((2025, 1), (2025, Month::January, 31))]
    #[case((2025, 2), (2025, Month::February, 28))]
    #[case((2024, 2), (2024, Month::February, 29))]
    #[case((1900, 2), (1900, Month::February, 28))]
    #[case((2000, 2), (2000, Month::February, 29))]
    #[case((2025, 4), (2025, Month::April, 30))]
    #[case((2025, 11), (2025, Month::November, 30))]
    #[case((MAX_YEAR, 12), (MAX_YEAR, Month::December, 31))]
    fn test_last_day_returns_last_date(
        #[case] (year, month): (i32, u8),
        #[case] (expected_year, expected_month, expected_day): (i32, Month, u8),
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        let expected = Date::from_calendar_date(expected_year, expected_month, expected_day)?;
        assert_eq!(ym.last_day(), expected);
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_contains {
    use super::*;

    // 年と月の両方が一致する日付だけを含むと判定することを確認
    #[rstest::rstest]
    #[case((2025, Month::February, 1), true)]
    #[case((2025, Month::February, 15), true)]
    #[case((2025, Month::February, 28), true)]
    #[case((2025, Month::January, 31), false)]
    #[case((2025, Month::March, 1), false)]
    #[case((2024, Month::February, 15), false)]
    #[case((2026, Month::February, 1), false)]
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
        assert!(ym.contains(ym.first_day()));
        assert!(ym.contains(ym.last_day()));
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_dates {
    use super::*;

    // 28日、29日、30日および31日の月で、最初の日付から最後の日付までを1日ずつ過不足なく返すことを確認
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
        assert_eq!(dates.first(), Some(&ym.first_day()));
        assert_eq!(dates.last(), Some(&ym.last_day()));
        assert!(
            dates
                .windows(2)
                .all(|pair| pair[0].next_day() == Some(pair[1]))
        );
        assert!(dates.iter().all(|&date| ym.contains(date)));
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_dates_to {
    use super::*;

    // 開始の年月の初日から終了の年月の末日までを過不足なく返すことを確認
    #[rstest::rstest]
    #[case((2025, 2), (2025, 2), 28)]
    #[case((2025, 2), (2025, 3), 59)]
    #[case((2023, 12), (2024, 2), 91)]
    #[case((MAX_YEAR, 12), (MAX_YEAR, 12), 31)]
    fn test_dates_to_yields_exact_range(
        #[case] (from_year, from_month): (i32, u8),
        #[case] (to_year, to_month): (i32, u8),
        #[case] expected_len: usize,
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(from_year, from_month)?;
        let to = YearMonth::new(to_year, to_month)?;
        let dates: Vec<Date> = from.dates_to(to)?.collect();
        assert_eq!(dates.len(), expected_len);
        assert_eq!(dates.first(), Some(&from.first_day()));
        assert_eq!(dates.last(), Some(&to.last_day()));
        assert!(
            dates
                .windows(2)
                .all(|pair| pair[0].next_day() == Some(pair[1]))
        );
        Ok(())
    }

    // 終了の年月が開始の年月より前の場合、エラーを返すことを確認
    #[rstest::rstest]
    #[case((2025, 2), (2025, 1))]
    #[case((2025, 1), (2024, 12))]
    #[case((MIN_YEAR, 2), (MIN_YEAR, 1))]
    fn test_dates_to_rejects_end_before_start(
        #[case] (from_year, from_month): (i32, u8),
        #[case] (to_year, to_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(from_year, from_month)?;
        let to = YearMonth::new(to_year, to_month)?;
        assert!(matches!(from.dates_to(to), Err(Error::EndBeforeStart)));
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_dates_to_max {
    use super::*;

    // 9999年12月31日まで走査して終了することを確認
    #[rstest::rstest]
    #[case(11, 61)]
    #[case(12, 31)]
    fn test_dates_to_max_yields_until_max_date(
        #[case] month: u8,
        #[case] expected_len: usize,
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(MAX_YEAR, month)?;
        let dates: Vec<Date> = from.dates_to_max().collect();
        assert_eq!(dates.len(), expected_len);
        assert_eq!(dates.first(), Some(&from.first_day()));
        assert_eq!(
            dates.last(),
            Some(&Date::from_calendar_date(MAX_YEAR, Month::December, 31)?)
        );
        Ok(())
    }

    // 最小の年月から走査した場合、1年1月1日から9999年12月31日までのすべての日付を返すことを確認
    #[test]
    fn test_dates_to_max_yields_all_dates_from_min() -> anyhow::Result<()> {
        let mut iter = YearMonth::MIN.dates_to_max();
        assert_eq!(iter.len(), 3_652_059);
        assert_eq!(
            iter.next(),
            Some(Date::from_calendar_date(MIN_YEAR, Month::January, 1)?)
        );
        assert_eq!(
            iter.next_back(),
            Some(Date::from_calendar_date(MAX_YEAR, Month::December, 31)?)
        );
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_from_str {
    use std::str::FromStr as _;

    use super::*;

    // 年と月の下限値、上限値およびその内側の値を表すYYYY-MM形式の文字列から年月を構築できることを確認
    #[rstest::rstest]
    #[case("0001-01", (MIN_YEAR, 1))]
    #[case("0001-12", (MIN_YEAR, 12))]
    #[case("0010-09", (10, 9))]
    #[case("2025-02", (2025, 2))]
    #[case("9999-01", (MAX_YEAR, 1))]
    #[case("9999-12", (MAX_YEAR, 12))]
    fn test_from_str_parses_iso_8601_strings(
        #[case] s: &str,
        #[case] (year, month): (i32, u8),
    ) -> anyhow::Result<()> {
        assert_eq!(YearMonth::from_str(s)?, YearMonth::new(year, month)?);
        Ok(())
    }

    // 形式は正しいが、範囲外の年または月を表す文字列を拒否することを確認
    #[rstest::rstest]
    #[case("0000-01", Error::InvalidYear(0))]
    #[case("2025-00", Error::InvalidMonth(0))]
    #[case("2025-13", Error::InvalidMonth(13))]
    #[case("2025-99", Error::InvalidMonth(99))]
    fn test_from_str_rejects_out_of_range_values(#[case] s: &str, #[case] expected: Error) {
        assert_eq!(YearMonth::from_str(s), Err(expected));
    }

    // ハイフンがない文字列を拒否することを確認
    #[rstest::rstest]
    #[case("")]
    #[case("2025")]
    #[case("202502")]
    #[case("2025/02")]
    fn test_from_str_rejects_missing_separator(#[case] s: &str) {
        assert_eq!(YearMonth::from_str(s), Err(Error::InvalidFormat(s.into())));
    }

    // 4桁より短いまたは長い年、符号、空白および数字以外の文字を含む年を拒否することを確認
    #[rstest::rstest]
    #[case("-02", "")]
    #[case("1-02", "1")]
    #[case("025-02", "025")]
    #[case("10000-01", "10000")]
    #[case("+2025-02", "+2025")]
    #[case(" 2025-02", " 2025")]
    #[case("20x5-02", "20x5")]
    #[case("２０２５-02", "２０２５")]
    fn test_from_str_rejects_malformed_year(#[case] s: &str, #[case] year: &str) {
        assert_eq!(
            YearMonth::from_str(s),
            Err(Error::InvalidYearFormat(year.into()))
        );
    }

    // 2桁より短いまたは長い月、符号、空白および数字以外の文字を含む月を拒否することを確認
    #[rstest::rstest]
    #[case("2025-", "")]
    #[case("2025-2", "2")]
    #[case("2025-002", "002")]
    #[case("2025-+2", "+2")]
    #[case("2025-02 ", "02 ")]
    #[case("2025-0x", "0x")]
    #[case("2025-02-01", "02-01")]
    fn test_from_str_rejects_malformed_month(#[case] s: &str, #[case] month: &str) {
        assert_eq!(
            YearMonth::from_str(s),
            Err(Error::InvalidMonthFormat(month.into()))
        );
    }
}

#[cfg(test)]
mod test_parse_fixed_digits {
    use super::*;

    // 指定した桁数のASCII数字だけからなる文字列を数値に変換することを確認
    #[rstest::rstest]
    #[case("0000", 4, Some(0))]
    #[case("0001", 4, Some(1))]
    #[case("9999", 4, Some(9999))]
    fn test_parse_fixed_digits_accepts_exact_digits(
        #[case] s: &str,
        #[case] digits: usize,
        #[case] expected: Option<i32>,
    ) {
        assert_eq!(parse_fixed_digits::<i32>(s, digits), expected);
    }

    // 桁数が1つ少ないまたは多い文字列、および数字以外の文字を含む文字列を拒否することを確認
    #[rstest::rstest]
    #[case("", 4)]
    #[case("001", 4)]
    #[case("00001", 4)]
    #[case("+001", 4)]
    #[case("-001", 4)]
    #[case(" 001", 4)]
    #[case("00a1", 4)]
    fn test_parse_fixed_digits_rejects_invalid_strings(#[case] s: &str, #[case] digits: usize) {
        assert_eq!(parse_fixed_digits::<i32>(s, digits), None);
    }
}

#[cfg(test)]
mod test_year_month_display {
    use std::str::FromStr as _;

    use super::*;

    // 年を4桁、月を2桁にゼロ埋めしたISO 8601のYYYY-MM形式で出力することを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, 1, "0001-01")]
    #[case(10, 9, "0010-09")]
    #[case(999, 12, "0999-12")]
    #[case(1000, 1, "1000-01")]
    #[case(2025, 12, "2025-12")]
    #[case(MAX_YEAR, 12, "9999-12")]
    fn test_display_formats_iso_8601(
        #[case] year: i32,
        #[case] month: u8,
        #[case] expected: &str,
    ) -> anyhow::Result<()> {
        assert_eq!(YearMonth::new(year, month)?.to_string(), expected);
        Ok(())
    }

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
}

#[cfg(test)]
mod test_year_month_ord {
    use std::cmp::Ordering;

    use super::*;

    // 年月を年、月の順に比較し、比較結果が対称であることを確認
    #[rstest::rstest]
    #[case((2025, 1), (2025, 1), Ordering::Equal)]
    #[case((2025, 1), (2025, 2), Ordering::Less)]
    #[case((2025, 2), (2025, 1), Ordering::Greater)]
    #[case((2024, 12), (2025, 1), Ordering::Less)]
    #[case((2025, 1), (2024, 12), Ordering::Greater)]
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

    // 年月の比較結果が、西暦0年1月から数えた月数の比較結果と一致することを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 1), (MIN_YEAR, 2))]
    #[case((MIN_YEAR, 12), (2, 1))]
    #[case((2024, 12), (2025, 1))]
    #[case((2025, 6), (2025, 6))]
    #[case((MAX_YEAR, 11), (MAX_YEAR, 12))]
    #[case((MAX_YEAR, 12), (MIN_YEAR, 1))]
    fn test_ord_matches_month_index_order(
        #[case] (lhs_year, lhs_month): (i32, u8),
        #[case] (rhs_year, rhs_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let lhs = YearMonth::new(lhs_year, lhs_month)?;
        let rhs = YearMonth::new(rhs_year, rhs_month)?;
        assert_eq!(
            lhs.cmp(&rhs),
            lhs.month_index().cmp(&rhs.month_index()),
            "lhs:{lhs}, rhs:{rhs}"
        );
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
    #[case(Error::InvalidYear(0), "the year is invalid: 0")]
    #[case(Error::InvalidMonth(13), "the month is invalid: 13")]
    #[case(Error::InvalidFormat("2025".into()), "the string format is invalid: 2025")]
    #[case(Error::InvalidYearFormat("xx".into()), "the string format of year is invalid: xx")]
    #[case(Error::InvalidMonthFormat("yy".into()), "the string format of month is invalid: yy")]
    #[case(Error::OutOfYearRange(10000), "the year is out of range: 10000")]
    #[case(
        Error::EndBeforeStart,
        "the end year-month is before the start year-month"
    )]
    fn test_error_display_message(#[case] error: Error, #[case] expected: &str) {
        assert_eq!(error.to_string(), expected);
    }
}

#[cfg(test)]
mod test_year_month_try_from_date {
    use super::*;

    // 年の下限と上限、月の初日と末日およびうるう日を含む日付から、その日付を含む年月を構築することを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, Month::January, 1), (MIN_YEAR, 1))]
    #[case((2025, Month::February, 1), (2025, 2))]
    #[case((2025, Month::February, 28), (2025, 2))]
    #[case((2024, Month::February, 29), (2024, 2))]
    #[case((2025, Month::December, 31), (2025, 12))]
    #[case((MAX_YEAR, Month::December, 31), (MAX_YEAR, 12))]
    fn test_try_from_date_returns_containing_year_month(
        #[case] (year, month, day): (i32, Month, u8),
        #[case] (expected_year, expected_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let date = Date::from_calendar_date(year, month, day)?;
        let ym = YearMonth::try_from(date)?;
        assert_eq!(ym, YearMonth::new(expected_year, expected_month)?);
        assert!(ym.contains(date), "date:{date}, ym:{ym}");
        Ok(())
    }

    // 年の下限より前の日付を拒否することを確認
    #[rstest::rstest]
    #[case((0, Month::December, 31), Error::InvalidYear(0))]
    #[case((0, Month::January, 1), Error::InvalidYear(0))]
    #[case((-1, Month::December, 31), Error::InvalidYear(-1))]
    fn test_try_from_date_rejects_year_before_min(
        #[case] (year, month, day): (i32, Month, u8),
        #[case] expected: Error,
    ) -> anyhow::Result<()> {
        let date = Date::from_calendar_date(year, month, day)?;
        assert_eq!(YearMonth::try_from(date), Err(expected));
        Ok(())
    }

    // timeクレートが表せる最小の日付を拒否することを確認
    #[test]
    fn test_try_from_date_rejects_date_min() {
        assert_eq!(
            YearMonth::try_from(Date::MIN),
            Err(Error::InvalidYear(Date::MIN.year()))
        );
    }

    // 年月の最初の日付と最後の日付から、元の年月へ戻ることを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, 1)]
    #[case(2024, 2)]
    #[case(MAX_YEAR, 12)]
    fn test_try_from_date_round_trips_with_first_and_last(
        #[case] year: i32,
        #[case] month: u8,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(YearMonth::try_from(ym.first_day())?, ym);
        assert_eq!(YearMonth::try_from(ym.last_day())?, ym);
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_month_index {
    use super::*;

    // 月数への変換と月数からの復元が、年の下限と上限および年の境目で元の年月に戻ることを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, 1)]
    #[case(2024, 12)]
    #[case(2025, 1)]
    #[case(MAX_YEAR, 12)]
    fn test_month_index_round_trips(#[case] year: i32, #[case] month: u8) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(YearMonth::from_month_index(ym.month_index()), Ok(ym));
        Ok(())
    }

    // 年の範囲外を表す月数を、その年を持つエラーで拒否することを確認
    #[rstest::rstest]
    #[case(-1, -1)]
    #[case(YearMonth::MIN.month_index() - 1, 0)]
    #[case(YearMonth::MAX.month_index() + 1, 10000)]
    fn test_from_month_index_rejects_out_of_range(#[case] index: i64, #[case] expected_year: i32) {
        assert_eq!(
            YearMonth::from_month_index(index),
            Err(Error::OutOfYearRange(expected_year))
        );
    }
}

#[cfg(test)]
mod test_year_month_add_months {
    use super::*;

    // 0か月、年をまたがない場合、年をまたぐ場合および上限までの正の月数で、後の年月を返すことを確認
    #[rstest::rstest]
    #[case((2025, 1), 0, (2025, 1))]
    #[case((2025, 1), 1, (2025, 2))]
    #[case((2025, 11), 1, (2025, 12))]
    #[case((2025, 12), 1, (2026, 1))]
    #[case((2025, 1), 11, (2025, 12))]
    #[case((2025, 1), 12, (2026, 1))]
    #[case((2025, 1), 13, (2026, 2))]
    #[case((MAX_YEAR, 11), 1, (MAX_YEAR, 12))]
    #[case((MIN_YEAR, 1), 119_987, (MAX_YEAR, 12))]
    fn test_add_months_returns_later_year_month(
        #[case] (year, month): (i32, u8),
        #[case] months: i32,
        #[case] (expected_year, expected_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        let expected = YearMonth::new(expected_year, expected_month)?;
        assert_eq!(ym.add_months(months)?, expected, "ym:{ym}, months:{months}");
        Ok(())
    }

    // 年をまたがない場合、年をまたぐ場合および下限までの負の月数で、前の年月を返すことを確認
    #[rstest::rstest]
    #[case((2025, 2), -1, (2025, 1))]
    #[case((2025, 1), -1, (2024, 12))]
    #[case((2025, 12), -11, (2025, 1))]
    #[case((2025, 12), -12, (2024, 12))]
    #[case((2025, 1), -12, (2024, 1))]
    #[case((2025, 1), -13, (2023, 12))]
    #[case((MIN_YEAR, 2), -1, (MIN_YEAR, 1))]
    #[case((MAX_YEAR, 12), -119_987, (MIN_YEAR, 1))]
    fn test_add_months_returns_earlier_year_month(
        #[case] (year, month): (i32, u8),
        #[case] months: i32,
        #[case] (expected_year, expected_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        let expected = YearMonth::new(expected_year, expected_month)?;
        assert_eq!(ym.add_months(months)?, expected, "ym:{ym}, months:{months}");
        Ok(())
    }

    // 結果が9999年12月より後、または1年1月より前になる月数で、結果の年を持つエラーを返すことを確認
    #[rstest::rstest]
    #[case((MAX_YEAR, 12), 1, 10000)]
    #[case((MAX_YEAR, 11), 2, 10000)]
    #[case((MIN_YEAR, 1), 119_988, 10000)]
    #[case((MIN_YEAR, 1), i32::MAX, 178_956_971)]
    #[case((MIN_YEAR, 1), -1, 0)]
    #[case((MIN_YEAR, 2), -2, 0)]
    #[case((MAX_YEAR, 12), -119_988, 0)]
    #[case((MAX_YEAR, 12), i32::MIN, -178_946_971)]
    #[case((MIN_YEAR, 1), i32::MIN, -178_956_970)]
    fn test_add_months_rejects_out_of_range(
        #[case] (year, month): (i32, u8),
        #[case] months: i32,
        #[case] expected_year: i32,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(
            ym.add_months(months),
            Err(Error::OutOfYearRange(expected_year)),
            "ym:{ym}, months:{months}"
        );
        Ok(())
    }

    // 2回に分けた移動が、月数の合計で1回だけ移動した結果と一致することを確認
    #[rstest::rstest]
    #[case(5, 7)]
    #[case(11, 13)]
    #[case(0, 24)]
    #[case(-5, -7)]
    #[case(13, -25)]
    #[case(-1, 1)]
    fn test_add_months_is_associative(
        #[case] first: i32,
        #[case] second: i32,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(2025, 6)?;
        assert_eq!(
            ym.add_months(first)?.add_months(second)?,
            ym.add_months(first + second)?
        );
        Ok(())
    }

    // 符号を反転した月数で移動すると、元の年月に戻ることを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 1), 0)]
    #[case((MIN_YEAR, 1), 119_987)]
    #[case((MAX_YEAR, 12), -119_987)]
    #[case((2025, 6), 1)]
    #[case((2025, 6), -18)]
    fn test_add_months_reverses_with_negated_months(
        #[case] (year, month): (i32, u8),
        #[case] months: i32,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(ym.add_months(months)?.add_months(-months)?, ym);
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_months_until {
    use super::*;

    // 同じ年月、隣接する年月、年をまたぐ年月および年月の下限と上限の間で、符号付きの月数を返すことを確認
    #[rstest::rstest]
    #[case((2025, 1), (2025, 1), 0)]
    #[case((2025, 1), (2025, 2), 1)]
    #[case((2025, 2), (2025, 1), -1)]
    #[case((2024, 12), (2025, 1), 1)]
    #[case((2025, 1), (2024, 12), -1)]
    #[case((2025, 1), (2025, 12), 11)]
    #[case((2025, 1), (2026, 1), 12)]
    #[case((2025, 1), (2026, 2), 13)]
    #[case((2025, 12), (2025, 1), -11)]
    #[case((2026, 1), (2025, 1), -12)]
    #[case((2026, 2), (2025, 1), -13)]
    #[case((MIN_YEAR, 1), (MAX_YEAR, 12), 119_987)]
    #[case((MAX_YEAR, 12), (MIN_YEAR, 1), -119_987)]
    fn test_months_until_returns_signed_difference(
        #[case] (from_year, from_month): (i32, u8),
        #[case] (to_year, to_month): (i32, u8),
        #[case] expected: i32,
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(from_year, from_month)?;
        let to = YearMonth::new(to_year, to_month)?;
        assert_eq!(from.months_until(to), expected, "from:{from}, to:{to}");
        Ok(())
    }

    // 引数を入れ替えると、符号だけが反転することを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 1), (MAX_YEAR, 12))]
    #[case((2024, 12), (2025, 1))]
    #[case((2025, 6), (2025, 6))]
    fn test_months_until_is_antisymmetric(
        #[case] (lhs_year, lhs_month): (i32, u8),
        #[case] (rhs_year, rhs_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let lhs = YearMonth::new(lhs_year, lhs_month)?;
        let rhs = YearMonth::new(rhs_year, rhs_month)?;
        assert_eq!(lhs.months_until(rhs), -rhs.months_until(lhs));
        Ok(())
    }

    // add_monthsに渡した月数を、そのまま差として返すことを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 1), 0)]
    #[case((MIN_YEAR, 1), 1)]
    #[case((MIN_YEAR, 1), 119_987)]
    #[case((MAX_YEAR, 12), -1)]
    #[case((MAX_YEAR, 12), -119_987)]
    #[case((2025, 6), 18)]
    #[case((2025, 6), -18)]
    fn test_months_until_inverts_add_months(
        #[case] (year, month): (i32, u8),
        #[case] months: i32,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(ym.months_until(ym.add_months(months)?), months);
        Ok(())
    }

    // 戻り値をadd_monthsに渡すと、引数に渡した年月が求まることを確認
    #[rstest::rstest]
    #[case((2025, 1), (2025, 1))]
    #[case((2024, 12), (2025, 1))]
    #[case((2025, 1), (2024, 12))]
    #[case((MIN_YEAR, 1), (MAX_YEAR, 12))]
    #[case((MAX_YEAR, 12), (MIN_YEAR, 1))]
    fn test_months_until_round_trips_with_add_months(
        #[case] (from_year, from_month): (i32, u8),
        #[case] (to_year, to_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(from_year, from_month)?;
        let to = YearMonth::new(to_year, to_month)?;
        assert_eq!(from.add_months(from.months_until(to))?, to);
        Ok(())
    }

    // 戻り値に1を加えた値が、イテレーターで走査する年月の数と一致することを確認
    #[rstest::rstest]
    #[case((2025, 1), (2025, 1))]
    #[case((2024, 12), (2025, 1))]
    #[case((2024, 1), (2025, 12))]
    fn test_months_until_plus_one_matches_iterator_count(
        #[case] (from_year, from_month): (i32, u8),
        #[case] (to_year, to_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(from_year, from_month)?;
        let to = YearMonth::new(to_year, to_month)?;
        let count = i32::try_from(from.months_to(to)?.count())?;
        assert_eq!(from.months_until(to) + 1, count);
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_min_max {
    use super::*;

    // 最小の年月と最大の年月が、構築処理で作れる年月の下限と上限に一致することを確認
    #[test]
    fn test_min_and_max_match_constructible_bounds() -> anyhow::Result<()> {
        assert_eq!(YearMonth::MIN, YearMonth::new(MIN_YEAR, 1)?);
        assert_eq!(YearMonth::MAX, YearMonth::new(MAX_YEAR, 12)?);
        Ok(())
    }

    // 最小の年月より前と、最大の年月より後の年月を求められないことを確認
    #[test]
    fn test_min_and_max_have_no_outer_neighbors() {
        assert_eq!(
            YearMonth::MIN.previous_month(),
            Err(Error::OutOfYearRange(0))
        );
        assert_eq!(
            YearMonth::MAX.next_month(),
            Err(Error::OutOfYearRange(10000))
        );
    }

    // 下限と上限およびその内側の年月が、最小の年月以上かつ最大の年月以下であることを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, 1)]
    #[case(MIN_YEAR, 2)]
    #[case(2025, 6)]
    #[case(MAX_YEAR, 11)]
    #[case(MAX_YEAR, 12)]
    fn test_min_and_max_bound_every_year_month(
        #[case] year: i32,
        #[case] month: u8,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert!(YearMonth::MIN <= ym && ym <= YearMonth::MAX, "ym:{ym}");
        Ok(())
    }

    // 終了の年月を指定しないイテレーターが、最大の年月で走査を終えることを確認
    #[rstest::rstest]
    #[case(MAX_YEAR, 1)]
    #[case(MAX_YEAR, 12)]
    fn test_months_to_max_ends_at_max(#[case] year: i32, #[case] month: u8) -> anyhow::Result<()> {
        let from = YearMonth::new(year, month)?;
        assert_eq!(from.months_to_max().next_back(), Some(YearMonth::MAX));
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_from_time_month {
    use super::*;

    // 年の下限、上限およびその内側の値と、最初と最後の月から年月を構築できることを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, Month::January, 1)]
    #[case(MIN_YEAR, Month::December, 12)]
    #[case(2025, Month::February, 2)]
    #[case(MAX_YEAR, Month::January, 1)]
    #[case(MAX_YEAR, Month::December, 12)]
    fn test_from_time_month_accepts_valid_year(
        #[case] year: i32,
        #[case] month: Month,
        #[case] expected_month: u8,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::from_time_month(year, month)?;
        assert_eq!(ym, YearMonth::new(year, expected_month)?);
        Ok(())
    }

    // 年の下限と上限のすぐ外側および型の極値で、範囲外の年を拒否することを確認
    #[rstest::rstest]
    #[case(i32::MIN)]
    #[case(MIN_YEAR - 1)]
    #[case(MAX_YEAR + 1)]
    #[case(i32::MAX)]
    fn test_from_time_month_rejects_invalid_year(#[case] year: i32) {
        assert_eq!(
            YearMonth::from_time_month(year, Month::January),
            Err(Error::InvalidYear(year))
        );
    }
}

#[cfg(test)]
mod test_year_month_time_month {
    use super::*;

    // 1月から12月までの各月を、対応するtime::Monthで返すことを確認
    #[rstest::rstest]
    #[case(1, Month::January)]
    #[case(2, Month::February)]
    #[case(3, Month::March)]
    #[case(4, Month::April)]
    #[case(5, Month::May)]
    #[case(6, Month::June)]
    #[case(7, Month::July)]
    #[case(8, Month::August)]
    #[case(9, Month::September)]
    #[case(10, Month::October)]
    #[case(11, Month::November)]
    #[case(12, Month::December)]
    fn test_time_month_returns_corresponding_month(
        #[case] month: u8,
        #[case] expected: Month,
    ) -> anyhow::Result<()> {
        assert_eq!(YearMonth::new(2025, month)?.time_month(), expected);
        Ok(())
    }

    // time::Monthで返した月から、元の年月を構築し直せることを確認
    #[rstest::rstest]
    #[case(YearMonth::MIN)]
    #[case(YearMonth::MAX)]
    fn test_time_month_round_trips_with_from_time_month(
        #[case] ym: YearMonth,
    ) -> anyhow::Result<()> {
        assert_eq!(YearMonth::from_time_month(ym.year(), ym.time_month())?, ym);
        Ok(())
    }
}

#[cfg(test)]
mod test_remaining_len {
    use super::*;

    // 先頭と末尾が同じ場合、隣り合う場合、および末尾が先頭を追い越した場合の要素数を確認
    #[rstest::rstest]
    #[case(5, 5, 1)]
    #[case(5, 6, 2)]
    #[case(5, 4, 0)]
    #[case(5, 0, 0)]
    #[case(0, 3_652_058, 3_652_059)]
    fn test_remaining_len_counts_inclusive_range(
        #[case] front: i64,
        #[case] back: i64,
        #[case] expected: usize,
    ) {
        assert_eq!(remaining_len(front, back), expected);
    }
}

#[cfg(test)]
mod test_months {
    use std::fmt::Debug;

    use super::*;

    fn months(from: (i32, u8), to: (i32, u8)) -> anyhow::Result<Months> {
        let from = YearMonth::new(from.0, from.1)?;
        let to = YearMonth::new(to.0, to.1)?;
        Ok(from.months_to(to)?)
    }

    // Monthsが、Debug、Clone、DoubleEndedIterator、ExactSizeIteratorおよびFusedIteratorを実装していることを確認
    #[test]
    fn test_months_implements_traits() {
        fn assert_traits<T>()
        where
            T: Debug + Clone + DoubleEndedIterator + ExactSizeIterator + FusedIterator,
        {
        }
        assert_traits::<Months>();
    }

    // 逆順に走査した結果が、正順に走査した結果を反転したものと一致することを確認
    #[rstest::rstest]
    #[case((2025, 1), (2025, 1))]
    #[case((2024, 11), (2025, 2))]
    #[case((MIN_YEAR, 1), (MIN_YEAR, 12))]
    #[case((MAX_YEAR, 1), (MAX_YEAR, 12))]
    fn test_months_rev_reverses_forward(
        #[case] from: (i32, u8),
        #[case] to: (i32, u8),
    ) -> anyhow::Result<()> {
        let mut forward: Vec<YearMonth> = months(from, to)?.collect();
        let backward: Vec<YearMonth> = months(from, to)?.rev().collect();
        forward.reverse();
        assert_eq!(backward, forward);
        Ok(())
    }

    // 要素数が奇数と偶数の場合に、前と後ろから交互に取り出した年月が重複も欠落もしないことを確認
    #[rstest::rstest]
    #[case((2025, 1), (2025, 5))]
    #[case((2025, 1), (2025, 4))]
    #[case((2024, 12), (2025, 1))]
    fn test_months_meets_in_middle(
        #[case] from: (i32, u8),
        #[case] to: (i32, u8),
    ) -> anyhow::Result<()> {
        let expected: Vec<YearMonth> = months(from, to)?.collect();
        let mut iter = months(from, to)?;
        let mut actual = Vec::with_capacity(expected.len());
        while let Some(front) = iter.next() {
            actual.push(front);
            if let Some(back) = iter.next_back() {
                actual.push(back);
            }
        }
        actual.sort();
        assert_eq!(actual, expected);
        Ok(())
    }

    // 要素が1つの場合、年をまたぐ場合、および下限から上限までの場合に、lenとsize_hintが要素数と一致することを確認
    #[rstest::rstest]
    #[case((2025, 1), (2025, 1), 1)]
    #[case((2024, 12), (2025, 1), 2)]
    #[case((2024, 1), (2025, 12), 24)]
    #[case((MIN_YEAR, 1), (MAX_YEAR, 12), 119_988)]
    fn test_months_len_matches_count(
        #[case] from: (i32, u8),
        #[case] to: (i32, u8),
        #[case] expected: usize,
    ) -> anyhow::Result<()> {
        let iter = months(from, to)?;
        assert_eq!(iter.len(), expected);
        assert_eq!(iter.size_hint(), (expected, Some(expected)));
        assert_eq!(iter.count(), expected);
        Ok(())
    }

    // 前と後ろから取り出すたびにlenが1ずつ減り、走査を終えると0になることを確認
    #[test]
    fn test_months_len_decreases_from_both_ends() -> anyhow::Result<()> {
        let mut iter = months((2025, 1), (2025, 3))?;
        assert_eq!(iter.len(), 3);
        iter.next();
        assert_eq!(iter.len(), 2);
        iter.next_back();
        assert_eq!(iter.len(), 1);
        iter.next();
        assert_eq!(iter.len(), 0);
        assert_eq!(iter.size_hint(), (0, Some(0)));
        Ok(())
    }

    // 下限と上限の年月を含む走査を終えた後も、nextとnext_backがNoneを返し続けることを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 1), (MIN_YEAR, 1))]
    #[case((MAX_YEAR, 12), (MAX_YEAR, 12))]
    fn test_months_is_fused(#[case] from: (i32, u8), #[case] to: (i32, u8)) -> anyhow::Result<()> {
        let mut iter = months(from, to)?;
        assert!(iter.next().is_some());
        for _ in 0..2 {
            assert_eq!(iter.next(), None);
            assert_eq!(iter.next_back(), None);
        }
        let mut iter = months(from, to)?;
        assert!(iter.next_back().is_some());
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next_back(), None);
        Ok(())
    }

    // 走査の途中で複製したイテレーターが、元のイテレーターと独立して進むことを確認
    #[test]
    fn test_months_clone_is_independent() -> anyhow::Result<()> {
        let mut original = months((2025, 1), (2025, 3))?;
        original.next();
        let cloned = original.clone();
        let rest: Vec<YearMonth> = original.collect();
        let cloned_rest: Vec<YearMonth> = cloned.collect();
        assert_eq!(cloned_rest, rest);
        assert_eq!(
            rest,
            vec![YearMonth::new(2025, 2)?, YearMonth::new(2025, 3)?]
        );
        Ok(())
    }
}

#[cfg(test)]
mod test_dates {
    use std::fmt::Debug;

    use super::*;

    // Datesが、Debug、Clone、DoubleEndedIterator、ExactSizeIteratorおよびFusedIteratorを実装していることを確認
    #[test]
    fn test_dates_implements_traits() {
        fn assert_traits<T>()
        where
            T: Debug + Clone + DoubleEndedIterator + ExactSizeIterator + FusedIterator,
        {
        }
        assert_traits::<Dates>();
    }

    // 逆順に走査した結果が、正順に走査した結果を反転したものと一致することを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 1), (MIN_YEAR, 1))]
    #[case((2023, 12), (2024, 2))]
    #[case((MAX_YEAR, 12), (MAX_YEAR, 12))]
    fn test_dates_rev_reverses_forward(
        #[case] from: (i32, u8),
        #[case] to: (i32, u8),
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(from.0, from.1)?;
        let to = YearMonth::new(to.0, to.1)?;
        let mut forward: Vec<Date> = from.dates_to(to)?.collect();
        let backward: Vec<Date> = from.dates_to(to)?.rev().collect();
        forward.reverse();
        assert_eq!(backward, forward);
        assert_eq!(backward.first(), Some(&to.last_day()));
        assert_eq!(backward.last(), Some(&from.first_day()));
        Ok(())
    }

    // 日数が偶数と奇数の月で、前と後ろから交互に取り出した日付が重複も欠落もしないことを確認
    #[rstest::rstest]
    #[case(2025, 2)]
    #[case(2025, 1)]
    fn test_dates_meets_in_middle(#[case] year: i32, #[case] month: u8) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        let expected: Vec<Date> = ym.dates().collect();
        let mut iter = ym.dates();
        let mut actual = Vec::with_capacity(expected.len());
        while let Some(front) = iter.next() {
            actual.push(front);
            if let Some(back) = iter.next_back() {
                actual.push(back);
            }
        }
        actual.sort();
        assert_eq!(actual, expected);
        Ok(())
    }

    // 28日、29日および31日の月と、下限から上限までの日付で、lenとsize_hintが日数と一致することを確認
    #[rstest::rstest]
    #[case((2025, 2), (2025, 2), 28)]
    #[case((2024, 2), (2024, 2), 29)]
    #[case((MIN_YEAR, 1), (MIN_YEAR, 1), 31)]
    #[case((MAX_YEAR, 12), (MAX_YEAR, 12), 31)]
    #[case((MIN_YEAR, 1), (MAX_YEAR, 12), 3_652_059)]
    fn test_dates_len_matches_count(
        #[case] from: (i32, u8),
        #[case] to: (i32, u8),
        #[case] expected: usize,
    ) -> anyhow::Result<()> {
        let from = YearMonth::new(from.0, from.1)?;
        let to = YearMonth::new(to.0, to.1)?;
        let iter = from.dates_to(to)?;
        assert_eq!(iter.len(), expected);
        assert_eq!(iter.size_hint(), (expected, Some(expected)));
        assert_eq!(iter.count(), expected);
        Ok(())
    }

    // 前と後ろから取り出すたびにlenが1ずつ減り、走査を終えると0になることを確認
    #[test]
    fn test_dates_len_decreases_from_both_ends() -> anyhow::Result<()> {
        let mut iter = YearMonth::new(2025, 2)?.dates();
        assert_eq!(iter.len(), 28);
        iter.next();
        assert_eq!(iter.len(), 27);
        iter.next_back();
        assert_eq!(iter.len(), 26);
        for _ in 0..26 {
            iter.next();
        }
        assert_eq!(iter.len(), 0);
        assert_eq!(iter.size_hint(), (0, Some(0)));
        Ok(())
    }

    // 下限と上限の日付を含む走査を終えた後も、nextとnext_backがNoneを返し続けることを確認
    #[rstest::rstest]
    #[case(YearMonth::MIN)]
    #[case(YearMonth::MAX)]
    fn test_dates_is_fused(#[case] ym: YearMonth) {
        let mut iter = ym.dates();
        assert_eq!(iter.by_ref().count(), usize::from(ym.days_in_month()));
        for _ in 0..2 {
            assert_eq!(iter.next(), None);
            assert_eq!(iter.next_back(), None);
        }
    }

    // 走査の途中で複製したイテレーターが、元のイテレーターと独立して進むことを確認
    #[test]
    fn test_dates_clone_is_independent() -> anyhow::Result<()> {
        let mut original = YearMonth::new(2025, 2)?.dates();
        original.next();
        let mut cloned = original.clone();
        assert_eq!(
            original.next(),
            Some(Date::from_calendar_date(2025, Month::February, 2)?)
        );
        assert_eq!(
            original.next(),
            Some(Date::from_calendar_date(2025, Month::February, 3)?)
        );
        assert_eq!(
            cloned.next(),
            Some(Date::from_calendar_date(2025, Month::February, 2)?)
        );
        assert_eq!(cloned.len(), 26);
        assert_eq!(original.len(), 25);
        Ok(())
    }
}

#[cfg(all(test, feature = "serde"))]
mod test_year_month_serde {
    use super::*;

    // 年の下限、上限およびその内側の年月を、YYYY-MM形式の文字列としてシリアライズすることを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 1), "\"0001-01\"")]
    #[case((2025, 2), "\"2025-02\"")]
    #[case((MAX_YEAR, 12), "\"9999-12\"")]
    fn test_serialize_as_iso_8601_string(
        #[case] (year, month): (i32, u8),
        #[case] expected: &str,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(serde_json::to_string(&ym)?, expected);
        Ok(())
    }

    // 年の下限、上限およびその内側の年月を表すYYYY-MM形式の文字列からデシリアライズすることを確認
    #[rstest::rstest]
    #[case("\"0001-01\"", (MIN_YEAR, 1))]
    #[case("\"2025-02\"", (2025, 2))]
    #[case("\"9999-12\"", (MAX_YEAR, 12))]
    fn test_deserialize_from_iso_8601_string(
        #[case] json: &str,
        #[case] (year, month): (i32, u8),
    ) -> anyhow::Result<()> {
        let ym: YearMonth = serde_json::from_str(json)?;
        assert_eq!(ym, YearMonth::new(year, month)?);
        Ok(())
    }

    // 借用できない所有権付きの文字列からもデシリアライズすることを確認
    #[test]
    fn test_deserialize_from_owned_string() -> anyhow::Result<()> {
        let value = serde_json::Value::String("2025-02".into());
        let ym: YearMonth = serde_json::from_value(value)?;
        assert_eq!(ym, YearMonth::new(2025, 2)?);
        Ok(())
    }

    // 年月の配列をシリアライズしてデシリアライズすると、元の配列に戻ることを確認
    #[test]
    fn test_serde_round_trips() -> anyhow::Result<()> {
        let expected = vec![YearMonth::MIN, YearMonth::new(2025, 2)?, YearMonth::MAX];
        let json = serde_json::to_string(&expected)?;
        assert_eq!(json, r#"["0001-01","2025-02","9999-12"]"#);
        let actual: Vec<YearMonth> = serde_json::from_str(&json)?;
        assert_eq!(actual, expected);
        Ok(())
    }

    // YYYY-MM形式でない文字列および範囲外の年月を表す文字列を、解析時のエラーメッセージとともに拒否することを確認
    #[rstest::rstest]
    #[case("\"2025-2\"", Error::InvalidMonthFormat("2".into()))]
    #[case("\"+2025-01\"", Error::InvalidYearFormat("+2025".into()))]
    #[case("\"202502\"", Error::InvalidFormat("202502".into()))]
    #[case("\"0000-01\"", Error::InvalidYear(0))]
    #[case("\"2025-13\"", Error::InvalidMonth(13))]
    fn test_deserialize_rejects_invalid_string(
        #[case] json: &str,
        #[case] expected: Error,
    ) -> anyhow::Result<()> {
        let result = serde_json::from_str::<YearMonth>(json);
        let Err(error) = result else {
            anyhow::bail!("{json} must be rejected, but got {result:?}");
        };
        assert!(
            error.to_string().contains(&expected.to_string()),
            "error:{error}, expected:{expected}"
        );
        Ok(())
    }

    // 文字列以外の値を、型が異なることを示すエラーで拒否することを確認
    #[rstest::rstest]
    #[case("202502")]
    #[case("null")]
    #[case("[2025, 2]")]
    #[case(r#"{"year": 2025, "month": 2}"#)]
    fn test_deserialize_rejects_non_string(#[case] json: &str) -> anyhow::Result<()> {
        let result = serde_json::from_str::<YearMonth>(json);
        let Err(error) = result else {
            anyhow::bail!("{json} must be rejected, but got {result:?}");
        };
        assert!(
            error.to_string().starts_with("invalid type"),
            "error:{error}"
        );
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_fiscal_year {
    use super::*;

    // 3月と4月の境目、年の始まりと終わり、および年の下限と上限で、年月が属する年度を返すことを確認
    #[rstest::rstest]
    #[case((2025, 1), 2024)]
    #[case((2025, 3), 2024)]
    #[case((2025, 4), 2025)]
    #[case((2025, 12), 2025)]
    #[case((MIN_YEAR, 1), 0)]
    #[case((MIN_YEAR, 3), 0)]
    #[case((MIN_YEAR, 4), 1)]
    #[case((MAX_YEAR, 3), 9998)]
    #[case((MAX_YEAR, 4), MAX_YEAR)]
    #[case((MAX_YEAR, 12), MAX_YEAR)]
    fn test_fiscal_year_starts_in_april(
        #[case] (year, month): (i32, u8),
        #[case] expected: i32,
    ) -> anyhow::Result<()> {
        assert_eq!(YearMonth::new(year, month)?.fiscal_year(), expected);
        Ok(())
    }

    // 年度を返すメソッドを、定数の初期化で評価できることを確認
    #[test]
    fn test_fiscal_year_is_evaluable_in_const_context() {
        const MIN_FISCAL_YEAR: i32 = YearMonth::MIN.fiscal_year();
        const MAX_FISCAL_YEAR: i32 = YearMonth::MAX.fiscal_year();
        assert_eq!(MIN_FISCAL_YEAR, 0);
        assert_eq!(MAX_FISCAL_YEAR, MAX_YEAR);
    }
}

#[cfg(test)]
mod test_year_month_fiscal_year_start_and_end {
    use super::*;

    // 年度の最初と最後の月、3月と4月の境目、および年の下限と上限の付近で、年度の4月と翌年の3月を返すことを確認
    #[rstest::rstest]
    #[case((2025, 4), (2025, 4), (2026, 3))]
    #[case((2025, 12), (2025, 4), (2026, 3))]
    #[case((2026, 1), (2025, 4), (2026, 3))]
    #[case((2026, 3), (2025, 4), (2026, 3))]
    #[case((2026, 4), (2026, 4), (2027, 3))]
    #[case((MIN_YEAR, 4), (MIN_YEAR, 4), (2, 3))]
    #[case((MAX_YEAR, 3), (9998, 4), (MAX_YEAR, 3))]
    fn test_fiscal_year_start_and_end_return_april_and_march(
        #[case] (year, month): (i32, u8),
        #[case] (start_year, start_month): (i32, u8),
        #[case] (end_year, end_month): (i32, u8),
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(
            ym.fiscal_year_start()?,
            YearMonth::new(start_year, start_month)?
        );
        assert_eq!(ym.fiscal_year_end()?, YearMonth::new(end_year, end_month)?);
        Ok(())
    }

    // 1年1月から3月までの年月では、年度の最初の年月である0年4月を表せず、エラーを返すことを確認
    #[rstest::rstest]
    #[case(1)]
    #[case(3)]
    fn test_fiscal_year_start_rejects_fiscal_year_zero(#[case] month: u8) -> anyhow::Result<()> {
        let ym = YearMonth::new(MIN_YEAR, month)?;
        assert_eq!(ym.fiscal_year_start(), Err(Error::OutOfYearRange(0)));
        assert_eq!(ym.fiscal_year_end()?, YearMonth::new(MIN_YEAR, 3)?);
        Ok(())
    }

    // 9999年4月から12月までの年月では、年度の最後の年月である10000年3月を表せず、エラーを返すことを確認
    #[rstest::rstest]
    #[case(4)]
    #[case(12)]
    fn test_fiscal_year_end_rejects_fiscal_year_max(#[case] month: u8) -> anyhow::Result<()> {
        let ym = YearMonth::new(MAX_YEAR, month)?;
        assert_eq!(ym.fiscal_year_end(), Err(Error::OutOfYearRange(10000)));
        assert_eq!(ym.fiscal_year_start()?, YearMonth::new(MAX_YEAR, 4)?);
        Ok(())
    }

    // 同じ年度に属するすべての年月が、同じ年度、同じ最初の年月および同じ最後の年月を返すことを確認
    #[test]
    fn test_fiscal_year_is_shared_by_all_months() -> anyhow::Result<()> {
        let start = YearMonth::new(2025, 4)?;
        for ym in start.months_to(YearMonth::new(2026, 3)?)? {
            assert_eq!(ym.fiscal_year(), 2025, "ym:{ym}");
            assert_eq!(ym.fiscal_year_start()?, start, "ym:{ym}");
            assert_eq!(ym.fiscal_year_end()?, YearMonth::new(2026, 3)?, "ym:{ym}");
        }
        Ok(())
    }

    // 年度の最初の年月が、年度と同じ年の4月であることを確認
    #[rstest::rstest]
    #[case(MIN_YEAR, 4)]
    #[case(2026, 2)]
    #[case(MAX_YEAR, 3)]
    fn test_fiscal_year_start_is_april_of_fiscal_year(
        #[case] year: i32,
        #[case] month: u8,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(
            ym.fiscal_year_start()?,
            YearMonth::new(ym.fiscal_year(), FISCAL_YEAR_START_MONTH)?
        );
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_months_since_fiscal_year_start {
    use super::*;

    // 4月を0として、翌年の3月の11まで、年度の最初の月からの月数を返すことを確認
    #[rstest::rstest]
    #[case(4, 0)]
    #[case(5, 1)]
    #[case(12, 8)]
    #[case(1, 9)]
    #[case(3, 11)]
    fn test_months_since_fiscal_year_start(
        #[case] month: u8,
        #[case] expected: i32,
    ) -> anyhow::Result<()> {
        assert_eq!(
            YearMonth::new(2025, month)?.months_since_fiscal_year_start(),
            expected
        );
        Ok(())
    }
}

#[cfg(test)]
mod test_year_month_fiscal_year_months {
    use super::*;

    // 年度の最初の月、途中の月および最後の月から、4月から翌年の3月までの12か月を順に返すことを確認
    #[rstest::rstest]
    #[case((2025, 4), 2025)]
    #[case((2025, 10), 2025)]
    #[case((2026, 3), 2025)]
    #[case((MIN_YEAR, 4), MIN_YEAR)]
    #[case((MAX_YEAR, 3), 9998)]
    fn test_fiscal_year_months_yields_april_to_march(
        #[case] (year, month): (i32, u8),
        #[case] fiscal_year: i32,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        let months: Vec<YearMonth> = ym.fiscal_year_months()?.collect();
        let start = YearMonth::new(fiscal_year, FISCAL_YEAR_START_MONTH)?;
        let expected: Vec<YearMonth> = start.months_to(start.add_months(11)?)?.collect();
        assert_eq!(months.len(), 12);
        assert_eq!(months, expected);
        assert!(months.iter().all(|m| m.fiscal_year() == fiscal_year));
        Ok(())
    }

    // 年度の最初または最後の年月を表せない年度では、エラーを返すことを確認
    #[rstest::rstest]
    #[case((MIN_YEAR, 1), Error::OutOfYearRange(0))]
    #[case((MIN_YEAR, 3), Error::OutOfYearRange(0))]
    #[case((MAX_YEAR, 4), Error::OutOfYearRange(10000))]
    #[case((MAX_YEAR, 12), Error::OutOfYearRange(10000))]
    fn test_fiscal_year_months_rejects_unrepresentable_fiscal_year(
        #[case] (year, month): (i32, u8),
        #[case] expected: Error,
    ) -> anyhow::Result<()> {
        let ym = YearMonth::new(year, month)?;
        assert_eq!(ym.fiscal_year_months().err(), Some(expected), "ym:{ym}");
        Ok(())
    }
}

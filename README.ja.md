# year-month

[English](https://github.com/kuroyasu67/year-month/blob/main/README.md)

`year-month`は、日付を含まない「年月」を扱うRustのライブラリです。
年月の計算、日付との変換および年月や日付の走査をまとめて提供します。

日付は、[time](https://crates.io/crates/time)クレートを使用して計算しています。

扱える年月は、1年1月から9999年12月までです。
範囲外の年月は作れないため、`YearMonth`型の値は常に有効な年月であることを保証します。
範囲外の年月になる計算は、`panic`せずにエラーを返します。

年度は、日本の慣習に従い4月に始まります。
したがって、1月から3月までの年月は前の年の年度に属します。

## フィーチャー

- `macros`フィーチャーを有効にすると、`year_month!(2026-12)`のようなリテラルから`YearMonth`を作る`year_month!`マクロを使えます。
- `serde`フィーチャーを有効にすると、`YearMonth`を`"2025-02"`の形の文字列としてシリアライズおよびデシリアライズできます。

## 使用例

```rust
use std::str::FromStr as _;

use year_month::YearMonth;

fn main() -> Result<(), year_month::Error> {
    let ym = YearMonth::from_str("2025-11")?;

    // 3か月後の年月を求める
    assert_eq!(ym.add_months(3)?.to_string(), "2026-02");

    // 負の月数を渡して、3か月前の年月を求める
    assert_eq!(ym.add_months(-3)?.to_string(), "2025-08");

    // 年月が属する年度を求める
    assert_eq!(YearMonth::new(2026, 1)?.fiscal_year(), 2025);

    // 2025年11月から2026年1月までを走査する
    let months: Vec<String> = ym
        .months_to(YearMonth::new(2026, 1)?)?
        .map(|ym| ym.to_string())
        .collect();
    assert_eq!(months, ["2025-11", "2025-12", "2026-01"]);

    // 年月の日数と最後の日付を求める
    let february = YearMonth::new(2024, 2)?;
    assert_eq!(february.days_in_month(), 29);
    assert_eq!(february.last_day().to_string(), "2024-02-29");

    Ok(())
}
```

## ライセンス

`year-month`は、[MIT License](https://github.com/kuroyasu67/year-month/blob/main/LICENSE-MIT)または[Apache License 2.0](https://github.com/kuroyasu67/year-month/blob/main/LICENSE-APACHE)のどちらかを選んで利用できます。

## 開発

開発に使うツールと手順は、[開発の手引き](https://github.com/kuroyasu67/year-month/blob/main/docs/development.md)を参照してください。

## 履歴

- v0.1.0
  - 2026-12-11
- v0.2.0
  - 2026-12-15
  - `add_months`メソッドの引数`months`を`u32`型から`i32`型に変更し、負の値を渡すと前の年月を返すように変更
  - 上記変更により、不要になった`sub_months`メソッドを削除
- v0.3.0
  - 2026-12-16
  - `iter`メソッドを、指定した年月まで走査する`months_to`メソッドと、`YearMonth::MAX`まで走査する`months_to_max`メソッドに分割
  - `dates_to_year_month`メソッドを、指定した年月の末日まで走査する`dates_to`メソッドと、9999年12月31日まで走査する`dates_to_max`メソッドに分割
  - イテレーター型の名前を、`YearMonthIterator`から`Months`に、`DateIterator`から`Dates`に変更
  - `next`メソッドの名前を`next_month`に、`prev`メソッドの名前を`previous_month`に変更
  - `first`メソッドの名前を`first_day`に、`last`メソッドの名前を`last_day`に変更
  - `number_of_days`メソッドの名前を`days_in_month`に変更
  - `Error::ToBeforeFrom`の名前を`Error::EndBeforeStart`に変更
  - `YearMonth`の公開メソッドが、`&self`の代わりに`self`を受け取るように変更
  - `year`、`month`および`fiscal_year`メソッドを`const fn`にして、定数の初期化で使えるように変更
- v0.3.1
  - 2026-12-16
  - READMEとrustdocのコメントを英語に翻訳し、日本語のREADMEをREADME.ja.mdに移動
  - crates.ioで初めて公開
- v0.3.2
  - 2026-12-21
  - `macros`フィーチャーで有効になる`year_month!`マクロを追加

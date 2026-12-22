# 開発の手引き

## Rustのバージョン

- 開発とCIで使うツールチェーンは、`rust-toolchain.toml`の`channel`で固定する。
- MSRV（Minimum Supported Rust Version）をルートの`Cargo.toml`にある`[workspace.package]`の`rust-version`に記述し、ビルドできる最も古いバージョンとする。
- CIの`msrv`ジョブが、MSRVのツールチェーンでビルドできることを確かめる。

## 開発で使用するツール

次のツールを使用する。

| ツール | 機能 | バージョン | 導入の方法 |
| --- | --- | --- | --- |
| `prek` | コミット前にフォーマッタやリンタを実行するGitフックを管理 | 0.6.0 | `cargo install --locked --version 0.6.0 prek` |
| `taplo` | TOMLファイルを整形および検査 | 0.10.0 | `cargo install --locked --version 0.10.0 taplo-cli` |
| `cargo-nextest` | テストを高速に並列実行 | 0.9.152 | `cargo install --locked --version 0.9.152 cargo-nextest` |
| `cargo-deny` | 依存クレートが持つライセンス、脆弱性および取得元を検査 | 0.22.3 | `cargo install --locked --version 0.22.3 cargo-deny` |
| `cargo-machete` | 使っていない依存クレートを検出 | 0.10.1 | `cargo install --locked --version 0.10.1 cargo-machete` |
| `cargo-hack` | フィーチャの組み合わせごとにビルドやテストを実行 | 0.6.47 | `cargo install --locked --version 0.6.47 cargo-hack` |
| `cargo-semver-checks` | セマンティックバージョニングに反する変更がないかを検査 | 0.52.0 | `cargo install --locked --version 0.52.0 cargo-semver-checks` |

- バージョンは、CIのワークフロー（`.github/workflows/ci.yml`）に記述したバージョンとそろえる。
- リポジトリを複製した後、`prek install`でGitフックを導入する。

## Gitフック

`gitleaks`と`actionlint`は、コンテナで実行する（`gitleaks-docker`と`actionlint-docker`）。
したがって、開発環境で`docker`コマンドを実行できなければならない。
Podmanを使う場合は、Podmanが提供するDocker互換の`docker`コマンドを導入する。

## よく使うコマンド

```sh
# 単体テストとドキュメントテスト
cargo nextest run --workspace --all-features
cargo test --workspace --doc --all-features

# リンター
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

# すべてのGitフック
prek run --all-files
```

## クレートの構成

このリポジトリは、次の2つのクレートで構成するワークスペースである。
ルートの`Cargo.toml`は、クレートを持たない仮想ワークスペースであり、2つのクレートに共通する設定とリンターの設定を記述する。

| クレート | 場所 | 内容 |
| --- | --- | --- |
| `year-month` | `year-month/` | `YearMonth`型などの本体 |
| `year-month-macros` | `year-month-macros/` | `year_month!`マクロを実装する手続き的マクロ |

- `year-month/`と`year-month-macros/`にある`README.md`、`LICENSE-MIT`および`LICENSE-APACHE`は、ルートのファイルへのシンボリックリンクとする。
- ユーザーは`year-month-macros`に直接依存せず、`year-month`の`macros`フィーチャーを有効にする。
- `year_month!`マクロが展開するコードは、`#[doc(hidden)]`を付けた`YearMonth::__from_macro`を呼び出す。
  したがって、`year-month`は`year-month-macros`のバージョンを`=`で固定し、2つのクレートを必ず一緒にリリースする。
- `year-month-macros`は`year-month`に依存できないため、年の下限値と上限値を独自の定数として持つ。
  `MIN_YEAR`または`MAX_YEAR`を変更する場合は、`year-month-macros/src/lib.rs`にある同じ名前の定数も変更する。
- `year_month!`マクロの文書は、`year-month`の再エクスポートに書く。
- rust-analyzerで`macros`フィーチャーのコードを解析するには、エディターの設定で`rust-analyzer.cargo.features`を`"all"`にする。

## リリース

1. `year-month-macros`を変更した場合は、`year-month-macros/Cargo.toml`の`version`と、`year-month/Cargo.toml`にある`year-month-macros`の`=`で固定したバージョンを、同じ値に更新する。
2. `cargo publish -p year-month-macros`で、`year-month-macros`を先に公開する。
3. `cargo publish -p year-month`で、`year-month`を公開する。

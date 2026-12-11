# 開発の手引き

本文書は、ソフトウェア開発標準が「リポジトリの文書で定めること」とする事項を定める。
本文書に記述しない事項は、ソフトウェア開発標準に従う。

## リポジトリの種類

`year-month`は、crates.ioに公開するライブラリである。
統合テストとコンテナを持たない。
バージョンを代表するクレートは`year-month`である。

## Rustのバージョン

- 開発とCIで使うツールチェーンは、`rust-toolchain.toml`の`channel`で固定する。
- MSRVは、`Cargo.toml`の`rust-version`に記述し、ビルドできる最も古いバージョンとする。
  現在のMSRVは1.88である。
  `let`チェーンと、RUSTSEC-2026-0009を修正した`time` 0.3.47以降が、Rust 1.88を必要とするためである。
- CIの`msrv`ジョブが、MSRVのツールチェーンでビルドできることを確かめる。

## リンターの設定

ソフトウェア開発標準が示すライブラリ向けのリンターの設定から、次を変更した。

- `clippy::iter_not_returning_iterator`を、`YearMonth::iter`に限って抑制する。
  `iter`は`Result`でイテレーターを返すため、このリンターに指摘される。
  公開しているAPIの名前を変えるかどうかは、別の変更で判断する。

## 開発に使うツール

開発者は、次のツールを導入する。

| ツール | バージョン | 導入の方法 |
| --- | --- | --- |
| `prek` | 0.6.0 | `cargo install --locked --version 0.6.0 prek` |
| `taplo` | 0.10.0 | `cargo install --locked --version 0.10.0 taplo-cli` |
| `cargo-nextest` | 0.9.152 | `cargo install --locked --version 0.9.152 cargo-nextest` |
| `cargo-deny` | 0.22.3 | `cargo install --locked --version 0.22.3 cargo-deny` |
| `cargo-machete` | 0.10.1 | `cargo install --locked --version 0.10.1 cargo-machete` |
| `cargo-hack` | 0.6.47 | `cargo install --locked --version 0.6.47 cargo-hack` |
| `cargo-semver-checks` | 0.52.0 | `cargo install --locked --version 0.52.0 cargo-semver-checks` |

- バージョンは、CIのワークフロー（`.github/workflows/ci.yml`）に記述したバージョンとそろえる。
- リポジトリを複製した後、`prek install`でGitフックを導入する。

## Gitフック

ソフトウェア開発標準は、`gitleaks`と`actionlint`を、Dockerのイメージで実行するフック（`gitleaks-docker`と`actionlint-docker`）で実行する。
一方、本リポジトリの開発者は、Dockerを使わない。
したがって、本リポジトリでは、`prek`がソースコードからビルドするフック（`gitleaks`と`actionlint`）を使う。

- `prek`は、Goのツールチェーンを必要に応じて導入し、フックをビルドする。
  したがって、開発者は`gitleaks`、`actionlint`およびGoを導入しなくてよい。
- 使うバージョンは、Dockerのイメージで実行するフックと同じく、`.pre-commit-config.yaml`の`rev`で決まる。
  したがって、開発者の環境とCIで同じバージョンを使え、Dependabotで更新できる。

## よく使うコマンド

```sh
# 単体テストとドキュメントテスト
cargo nextest run --all-features
cargo test --doc --all-features

# リンター
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

# すべてのGitフック
prek run --all-files
```

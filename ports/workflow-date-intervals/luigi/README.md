# luigi-iso-week

[English](#english) · [日本語](#日本語)

## English

Resolve a workflow date to its ISO week interval. The reference is `luigi.date_interval.Week.from_date`. Returns Luigi’s week identifier, inclusive start date and exclusive end date for an ISO date in years 0002–9998.

From the workspace root

```sh
cargo run --locked -p luigi-iso-week
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":"2021-01-01"}' \
  http://127.0.0.1:8232/week-interval
```

Example response

```json
["2020-W53","2020-12-28","2021-01-04"]
```

Use `BIND_ADDR` to set the listen address or call `luigi_iso_week::week_interval` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port luigi-iso-week` to check this endpoint against Python.

[luigi 3.8.1](https://pypi.org/project/luigi/3.8.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ワークフローの日付をISO週の区間に変換。Python原版の `luigi.date_interval.Week.from_date` に対応します。0002〜9998年のISO日付から、Luigiの週識別子、開始日、終了日（含まない）を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p luigi-iso-week
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":"2021-01-01"}' \
  http://127.0.0.1:8232/week-interval
```

応答例

```json
["2020-W53","2020-12-28","2021-01-04"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `luigi_iso_week::week_interval` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port luigi-iso-week` を付けると単体で検証できます。

[luigi 3.8.1](https://pypi.org/project/luigi/3.8.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# altair-shorthand

[English](#english) · [日本語](#日本語)

## English

Parse Vega-Lite field shorthand. The reference is `altair.utils.parse_shorthand`. Supports plain fields, Q/N/O/T/G types, count, sum, mean, median, min, max, and year, month, day, date, yearmonth time units. Field names exclude colons, parentheses and backslashes.

From the workspace root

```sh
cargo run --locked -p altair-shorthand
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"shorthand":"mean(price):Q"}' \
  http://127.0.0.1:8094/parse
```

Example response

```json
{"aggregate":"mean","field":"price","type":"quantitative"}
```

Use `BIND_ADDR` to set the listen address or call `altair_shorthand::parse` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port altair-shorthand` to check this endpoint against Python.

[altair 6.3.0](https://pypi.org/project/altair/6.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Vega-Liteのフィールド短縮記法を解析。Python原版の `altair.utils.parse_shorthand` に対応します。通常のフィールド名、Q/N/O/T/G、count・sum・mean・median・min・max、year・month・day・date・yearmonthに対応します。フィールド名にはコロン・丸括弧・バックスラッシュを含められません。

ワークスペースのルートで起動

```sh
cargo run --locked -p altair-shorthand
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"shorthand":"mean(price):Q"}' \
  http://127.0.0.1:8094/parse
```

応答例

```json
{"aggregate":"mean","field":"price","type":"quantitative"}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `altair_shorthand::parse` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port altair-shorthand` を付けると単体で検証できます。

[altair 6.3.0](https://pypi.org/project/altair/6.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

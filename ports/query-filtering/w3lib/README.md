# w3lib-query-cleaner

[English](#english) · [日本語](#日本語)

## English

Keep or remove URL query parameters. The reference is `w3lib.url.url_query_cleaner`. Operates on raw keys with & and = separators, preserving encoded text and pair order. Configure duplicate and fragment handling.

From the workspace root

```sh
cargo run --locked -p w3lib-query-cleaner
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"url":"/search?lang=ja&q=a&q=b#top","keys":["q"],"remove":false,"unique":false,"keep_fragment":true}' \
  http://127.0.0.1:8101/clean
```

Example response

```json
"/search?q=a&q=b#top"
```

Use `BIND_ADDR` to set the listen address or call `w3lib_query_cleaner::clean` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port w3lib-query-cleaner` to check this endpoint against Python.

[w3lib 2.6.0](https://pypi.org/project/w3lib/2.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

URLクエリの項目を指定して保持・除去。Python原版の `w3lib.url.url_query_cleaner` に対応します。区切り記号は & と = です。生のキーで比較し、符号化済みの文字列と順序を保持します。重複項目とフラグメントの扱いを指定できます。

ワークスペースのルートで起動

```sh
cargo run --locked -p w3lib-query-cleaner
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"url":"/search?lang=ja&q=a&q=b#top","keys":["q"],"remove":false,"unique":false,"keep_fragment":true}' \
  http://127.0.0.1:8101/clean
```

応答例

```json
"/search?q=a&q=b#top"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `w3lib_query_cleaner::clean` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port w3lib-query-cleaner` を付けると単体で検証できます。

[w3lib 2.6.0](https://pypi.org/project/w3lib/2.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

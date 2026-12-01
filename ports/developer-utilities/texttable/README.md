# texttable-aligned-rows

[English](#english) · [日本語](#日本語)

## English

Align text columns. The reference is `texttable.Texttable.draw`. Renders left-aligned rectangular ASCII tables without borders or headers, using text columns and unlimited width.

From the workspace root

```sh
cargo run --locked -p texttable-aligned-rows
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rows":[["tea","1"],["coffee","12"]]}' \
  http://127.0.0.1:8300/aligned-rows
```

Example response

```json
"tea      1 \ncoffee   12"
```

Use `BIND_ADDR` to set the listen address or call `texttable_aligned_rows::aligned_rows` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port texttable-aligned-rows` to check this endpoint against Python.

[texttable 1.7.4](https://pypi.org/project/texttable/1.7.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

表の列を左揃えで整列。Python原版の `texttable.Texttable.draw` に対応します。ASCII文字列の矩形表を、ヘッダー・罫線・幅制限なしで整形します。

ワークスペースのルートで起動

```sh
cargo run --locked -p texttable-aligned-rows
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rows":[["tea","1"],["coffee","12"]]}' \
  http://127.0.0.1:8300/aligned-rows
```

応答例

```json
"tea      1 \ncoffee   12"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `texttable_aligned_rows::aligned_rows` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port texttable-aligned-rows` を付けると単体で検証できます。

[texttable 1.7.4](https://pypi.org/project/texttable/1.7.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

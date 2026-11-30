# black-line-ranges

[English](#english) · [日本語](#日本語)

## English

Clip formatting ranges to source lines. The reference is `black.ranges.sanitized_lines`. Uses one-based inclusive input ranges. Wholly out-of-bounds or inverted ranges are dropped; input order is preserved.

From the workspace root

```sh
cargo run --locked -p black-line-ranges
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"a\nb\nc\n","ranges":[[0,2],[3,10],[7,8]]}' \
  http://127.0.0.1:8108/sanitize
```

Example response

```json
[[1,2],[3,3]]
```

Use `BIND_ADDR` to set the listen address or call `black_line_ranges::sanitize` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port black-line-ranges` to check this endpoint against Python.

[black 26.10.1](https://pypi.org/project/black/26.10.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

フォーマッターの対象行をソース範囲に収める。Python原版の `black.ranges.sanitized_lines` に対応します。1始まりで両端を含む行範囲を指定します。全体が範囲外または逆順の区間を除き、入力順を保持します。

ワークスペースのルートで起動

```sh
cargo run --locked -p black-line-ranges
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"a\nb\nc\n","ranges":[[0,2],[3,10],[7,8]]}' \
  http://127.0.0.1:8108/sanitize
```

応答例

```json
[[1,2],[3,3]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `black_line_ranges::sanitize` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port black-line-ranges` を付けると単体で検証できます。

[black 26.10.1](https://pypi.org/project/black/26.10.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

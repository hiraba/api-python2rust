# bottle-byte-ranges

[English](#english) · [日本語](#日本語)

## English

Resolve HTTP byte ranges against a resource length. The reference is `bottle.parse_range_header`. Supports open-ended, suffix and inclusive byte ranges with ASCII decimal bounds. Returns half-open intervals in input order, skipping unsatisfiable ranges.

From the workspace root

```sh
cargo run --locked -p bottle-byte-ranges
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"header":"bytes=0-2,5-,-2","length":8}' \
  http://127.0.0.1:8129/byte-ranges
```

Example response

```json
[[0,3],[5,8],[6,8]]
```

Use `BIND_ADDR` to set the listen address or call `bottle_byte_ranges::byte_ranges` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port bottle-byte-ranges` to check this endpoint against Python.

[bottle 0.13.5](https://pypi.org/project/bottle/0.13.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

リソース長からHTTPのバイト範囲を解決。Python原版の `bottle.parse_range_header` に対応します。ASCII十進数による終端省略・末尾指定・両端指定に対応します。満たせない項目を除き、入力順に半開区間で返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p bottle-byte-ranges
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"header":"bytes=0-2,5-,-2","length":8}' \
  http://127.0.0.1:8129/byte-ranges
```

応答例

```json
[[0,3],[5,8],[6,8]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `bottle_byte_ranges::byte_ranges` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port bottle-byte-ranges` を付けると単体で検証できます。

[bottle 0.13.5](https://pypi.org/project/bottle/0.13.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# mistletoe-heading-levels

[English](#english) · [日本語](#日本語)

## English

Extract Markdown ATX heading levels. The reference is `mistletoe.Document`. Accepts single-line plain headings and blank lines with up to three leading spaces and optional closing hashes.

From the workspace root

```sh
cargo run --locked -p mistletoe-heading-levels
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"# Start\n\n  ### Three ###"}' \
  http://127.0.0.1:8272/heading-levels
```

Example response

```json
[1,3]
```

Use `BIND_ADDR` to set the listen address or call `mistletoe_heading_levels::heading_levels` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port mistletoe-heading-levels` to check this endpoint against Python.

[mistletoe 1.6.0](https://pypi.org/project/mistletoe/1.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

MarkdownのATX見出しレベルを抽出。Python原版の `mistletoe.Document` に対応します。空行と1行のATX見出しを扱い、先頭の空白3文字までと末尾のシャープに対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p mistletoe-heading-levels
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"# Start\n\n  ### Three ###"}' \
  http://127.0.0.1:8272/heading-levels
```

応答例

```json
[1,3]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `mistletoe_heading_levels::heading_levels` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port mistletoe-heading-levels` を付けると単体で検証できます。

[mistletoe 1.6.0](https://pypi.org/project/mistletoe/1.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

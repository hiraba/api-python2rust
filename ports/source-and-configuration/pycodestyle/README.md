# pycodestyle-indent-widths

[English](#english) · [日本語](#日本語)

## English

Measure leading indentation. The reference is `pycodestyle.expand_indent`. Computes each line's indentation with tab stops every eight columns. Input lines use spaces, tabs and printable characters.

From the workspace root

```sh
cargo run --locked -p pycodestyle-indent-widths
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"lines":["  x"," \tx","\t  y",""]}' \
  http://127.0.0.1:8358/indent-widths
```

Example response

```json
[2,8,10,0]
```

Use `BIND_ADDR` to set the listen address or call `pycodestyle_indent_widths::indent_widths` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port pycodestyle-indent-widths` to check this endpoint against Python.

[pycodestyle 2.15.0](https://pypi.org/project/pycodestyle/2.15.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

行頭インデント幅を測る。Python原版の `pycodestyle.expand_indent` に対応します。空白・タブ・表示文字から成る行を受け取り、タブストップを8列として数えます。

ワークスペースのルートで起動

```sh
cargo run --locked -p pycodestyle-indent-widths
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"lines":["  x"," \tx","\t  y",""]}' \
  http://127.0.0.1:8358/indent-widths
```

応答例

```json
[2,8,10,0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pycodestyle_indent_widths::indent_widths` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port pycodestyle-indent-widths` を付けると単体で検証できます。

[pycodestyle 2.15.0](https://pypi.org/project/pycodestyle/2.15.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

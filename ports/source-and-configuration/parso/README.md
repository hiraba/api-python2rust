# parso-source-lines

[English](#english) · [日本語](#日本語)

## English

Split Python source into physical lines. The reference is `parso.utils.split_lines`. Supports optional line endings and retains the final empty line. Form feeds are preserved.

From the workspace root

```sh
cargo run --locked -p parso-source-lines
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"a\r\nb\fc\n","keepends":true}' \
  http://127.0.0.1:8355/source-lines
```

Example response

```json
["a\r\n","b\fc\n",""]
```

Use `BIND_ADDR` to set the listen address or call `parso_source_lines::source_lines` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port parso-source-lines` to check this endpoint against Python.

[parso 0.8.7](https://pypi.org/project/parso/0.8.7/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Pythonソースを物理行に分割。Python原版の `parso.utils.split_lines` に対応します。改行の保持を選べ、末尾の空行とフォームフィードも扱います。

ワークスペースのルートで起動

```sh
cargo run --locked -p parso-source-lines
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"a\r\nb\fc\n","keepends":true}' \
  http://127.0.0.1:8355/source-lines
```

応答例

```json
["a\r\n","b\fc\n",""]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `parso_source_lines::source_lines` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port parso-source-lines` を付けると単体で検証できます。

[parso 0.8.7](https://pypi.org/project/parso/0.8.7/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

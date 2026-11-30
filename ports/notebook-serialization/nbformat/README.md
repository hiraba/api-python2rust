# nbformat-split-lines

[English](#english) · [日本語](#日本語)

## English

Split notebook text into version-control-friendly lines. The reference is `nbformat.v4.rwbase.split_lines`. Accepts v4 notebook objects with cells, code outputs and attachment MIME bundles. Splits only the text fields handled by nbformat and retains line endings.

From the workspace root

```sh
cargo run --locked -p nbformat-split-lines
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"notebook":{"cells":[{"cell_type":"markdown","source":"One\nTwo\n"}]}}' \
  http://127.0.0.1:8116/split-lines
```

Example response

```json
{"cells":[{"cell_type":"markdown","source":["One\n","Two\n"]}]}
```

Use `BIND_ADDR` to set the listen address or call `nbformat_split_lines::split_lines` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port nbformat-split-lines` to check this endpoint against Python.

[nbformat 5.11.1](https://pypi.org/project/nbformat/5.11.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ノートブックのテキストを差分管理用の行配列に変換。Python原版の `nbformat.v4.rwbase.split_lines` に対応します。v4ノートブックのセル・コード出力・添付MIMEデータを扱います。原版が指定するテキストだけを改行を保った配列に変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p nbformat-split-lines
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"notebook":{"cells":[{"cell_type":"markdown","source":"One\nTwo\n"}]}}' \
  http://127.0.0.1:8116/split-lines
```

応答例

```json
{"cells":[{"cell_type":"markdown","source":["One\n","Two\n"]}]}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `nbformat_split_lines::split_lines` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port nbformat-split-lines` を付けると単体で検証できます。

[nbformat 5.11.1](https://pypi.org/project/nbformat/5.11.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

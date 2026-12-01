# python-box-dotted-value

[English](#english) · [日本語](#日本語)

## English

Look up nested dictionary values. The reference is `box.Box.__getitem__`. Uses dotted object keys with box_dots enabled. Each path segment must be a nonempty object key without a literal dot.

From the workspace root

```sh
cargo run --locked -p python-box-dotted-value
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"document":{"tea":{"color":"green","tags":["hot"]}},"path":"tea.color"}' \
  http://127.0.0.1:8359/dotted-value
```

Example response

```json
"green"
```

Use `BIND_ADDR` to set the listen address or call `python_box_dotted_value::dotted_value` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port python-box-dotted-value` to check this endpoint against Python.

[python-box 8.0.1](https://pypi.org/project/python-box/8.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ドット区切りで辞書を検索。Python原版の `box.Box.__getitem__` に対応します。box_dotsを有効にした入れ子の辞書に対応し、各要素をオブジェクトのキーとして検索します。

ワークスペースのルートで起動

```sh
cargo run --locked -p python-box-dotted-value
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"document":{"tea":{"color":"green","tags":["hot"]}},"path":"tea.color"}' \
  http://127.0.0.1:8359/dotted-value
```

応答例

```json
"green"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `python_box_dotted_value::dotted_value` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port python-box-dotted-value` を付けると単体で検証できます。

[python-box 8.0.1](https://pypi.org/project/python-box/8.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

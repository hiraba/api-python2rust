# toml-scalar-table

[English](#english) · [日本語](#日本語)

## English

Serialize an ordered TOML table. The reference is `toml.dumps`. Accepts bare keys and integers, booleans, simple single-line strings or arrays of integers. Array spacing follows the Python encoder.

From the workspace root

```sh
cargo run --locked -p toml-scalar-table
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":[["name","tea"],["sizes",[1,3]],["iced",true]]}' \
  http://127.0.0.1:8360/scalar-table
```

Example response

```json
"name = \"tea\"\nsizes = [ 1, 3,]\niced = true\n"
```

Use `BIND_ADDR` to set the listen address or call `toml_scalar_table::scalar_table` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port toml-scalar-table` to check this endpoint against Python.

[toml 0.10.2](https://pypi.org/project/toml/0.10.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

順序付きTOMLテーブルを書き出す。Python原版の `toml.dumps` に対応します。裸のキー、整数・真偽値・単純な1行文字列・整数配列を扱い、原版の空白を再現します。

ワークスペースのルートで起動

```sh
cargo run --locked -p toml-scalar-table
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":[["name","tea"],["sizes",[1,3]],["iced",true]]}' \
  http://127.0.0.1:8360/scalar-table
```

応答例

```json
"name = \"tea\"\nsizes = [ 1, 3,]\niced = true\n"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `toml_scalar_table::scalar_table` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port toml-scalar-table` を付けると単体で検証できます。

[toml 0.10.2](https://pypi.org/project/toml/0.10.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

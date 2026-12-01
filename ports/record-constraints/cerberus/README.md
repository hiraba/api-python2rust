# cerberus-integer-schema

[English](#english) · [日本語](#日本語)

## English

Validate records against integer field rules. The reference is `cerberus.Validator.validate`. Validates JSON objects against required, min and max rules with configurable unknown-field handling. Supports signed 64-bit integers and Python boolean-as-integer semantics.

From the workspace root

```sh
cargo run --locked -p cerberus-integer-schema
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rules":{"age":{"required":true,"min":0,"max":120}},"record":{"age":30},"allow_unknown":false}' \
  http://127.0.0.1:8205/validate-record
```

Example response

```json
true
```

Use `BIND_ADDR` to set the listen address or call `cerberus_integer_schema::validate_record` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port cerberus-integer-schema` to check this endpoint against Python.

[Cerberus 1.3.8](https://pypi.org/project/Cerberus/1.3.8/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

整数フィールドの規則でレコードを検証。Python原版の `cerberus.Validator.validate` に対応します。整数の必須・最小・最大規則と未知フィールドの許可設定を扱い、符号付き64ビット整数とPythonの真偽値に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p cerberus-integer-schema
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rules":{"age":{"required":true,"min":0,"max":120}},"record":{"age":30},"allow_unknown":false}' \
  http://127.0.0.1:8205/validate-record
```

応答例

```json
true
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `cerberus_integer_schema::validate_record` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port cerberus-integer-schema` を付けると単体で検証できます。

[Cerberus 1.3.8](https://pypi.org/project/Cerberus/1.3.8/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# marshmallow-boolean

[English](#english) · [日本語](#日本語)

## English

Deserialize boolean fields using Marshmallow tokens. The reference is `marshmallow.fields.Boolean.deserialize`. Uses the default truthy and falsy sets. Accepts booleans, numeric 0 or 1 and the exact string spellings recognized by the field.

From the workspace root

```sh
cargo run --locked -p marshmallow-boolean
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"YES"}' \
  http://127.0.0.1:8075/deserialize-bool
```

Example response

```json
true
```

Use `BIND_ADDR` to set the listen address or call `marshmallow_boolean::deserialize_bool` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port marshmallow-boolean` to check this endpoint against Python.

[marshmallow 4.4.0](https://pypi.org/project/marshmallow/4.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Marshmallowの規則で真偽値フィールドを読み取り。Python原版の `marshmallow.fields.Boolean.deserialize` に対応します。既定の真偽集合を使い、真偽値、数値の0・1、および原版が認識する文字列表記を扱います。

ワークスペースのルートで起動

```sh
cargo run --locked -p marshmallow-boolean
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"YES"}' \
  http://127.0.0.1:8075/deserialize-bool
```

応答例

```json
true
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `marshmallow_boolean::deserialize_bool` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port marshmallow-boolean` を付けると単体で検証できます。

[marshmallow 4.4.0](https://pypi.org/project/marshmallow/4.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

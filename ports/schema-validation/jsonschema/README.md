# jsonschema-core

[English](#english) · [日本語](#日本語)

## English

Validate nested JSON using a local subset of Draft 2020-12. `jsonschema.Draft202012Validator.is_valid` is the Python reference. Schemas are objects supporting single-valued type, required, properties, boolean additionalProperties, items, minItems, maxItems, minLength and maxLength. Unknown keywords are rejected. A valid schema returns a boolean for the instance. Evaluation has a 200,000-step budget.

From the workspace root

```sh
cargo run --locked -p jsonschema-core
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"schema":{"type":"object","required":["id"],"properties":{"id":{"type":"integer"}}},"instance":{"id":7}}' \
  http://127.0.0.1:8035/is-valid
```

Example response

```json
true
```

Use `BIND_ADDR` to change the listener or call `jsonschema_core::is_valid` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port jsonschema-core`.

[jsonschema 4.26.0](https://pypi.org/project/jsonschema/4.26.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

Draft 2020-12の基本キーワードで入れ子のJSONを検証。`jsonschema.Draft202012Validator.is_valid` を移植しました。オブジェクト形式のスキーマを使います。単一のtype、required、properties、真偽値のadditionalProperties、items、minItems・maxItems・minLength・maxLengthに対応します。ほかのキーワードはエラーです。妥当性を真偽値で返し、評価予算は200,000ステップです。

ワークスペースのルートから起動

```sh
cargo run --locked -p jsonschema-core
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"schema":{"type":"object","required":["id"],"properties":{"id":{"type":"integer"}}},"instance":{"id":7}}' \
  http://127.0.0.1:8035/is-valid
```

応答例

```json
true
```

待受先は `BIND_ADDR` で変更できます。Rustからは `jsonschema_core::is_valid` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port jsonschema-core` で選択できます。

[jsonschema 4.26.0](https://pypi.org/project/jsonschema/4.26.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)

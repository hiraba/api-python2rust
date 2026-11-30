# boto3-dynamodb-types

[English](#english) · [日本語](#日本語)

## English

Encode JSON data as DynamoDB attribute values. The reference is `boto3.dynamodb.types.TypeSerializer.serialize`. Supports null, bool, strings, integer JSON numbers, lists and maps. Number strings retain exact 64-bit integer values.

From the workspace root

```sh
cargo run --locked -p boto3-dynamodb-types
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":{"id":42,"labels":["new",null],"ok":true}}' \
  http://127.0.0.1:8102/serialize
```

Example response

```json
{"M":{"id":{"N":"42"},"labels":{"L":[{"S":"new"},{"NULL":true}]},"ok":{"BOOL":true}}}
```

Use `BIND_ADDR` to set the listen address or call `boto3_dynamodb_types::serialize` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port boto3-dynamodb-types` to check this endpoint against Python.

[boto3 1.44.15](https://pypi.org/project/boto3/1.44.15/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

JSONをDynamoDBの属性値形式に変換。Python原版の `boto3.dynamodb.types.TypeSerializer.serialize` に対応します。null、真偽値、文字列、64ビット整数、リスト、マップを扱います。数値は正確な整数文字列として格納します。

ワークスペースのルートで起動

```sh
cargo run --locked -p boto3-dynamodb-types
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":{"id":42,"labels":["new",null],"ok":true}}' \
  http://127.0.0.1:8102/serialize
```

応答例

```json
{"M":{"id":{"N":"42"},"labels":{"L":[{"S":"new"},{"NULL":true}]},"ok":{"BOOL":true}}}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `boto3_dynamodb_types::serialize` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port boto3-dynamodb-types` を付けると単体で検証できます。

[boto3 1.44.15](https://pypi.org/project/boto3/1.44.15/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

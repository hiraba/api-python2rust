# fastapi-encoder

[English](#english) · [日本語](#日本語)

## English

Project JSON fields and omit null values. `fastapi.encoders.jsonable_encoder` is the Python reference. Accept JSON input, top-level string-key include/exclude sets, exclude_none and sqlalchemy_safe. Filters apply to each object within a top-level array. Nested values retain the recursive null and SQLAlchemy key rules.

From the workspace root

```sh
cargo run --locked -p fastapi-encoder
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"object":{"name":"Ada","city":null,"_sa_state":1},"exclude_none":true}' \
  http://127.0.0.1:8040/jsonable-encoder
```

Example response

```json
{"name":"Ada"}
```

Use `BIND_ADDR` to change the listener or call `fastapi_encoder::jsonable_encoder` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port fastapi-encoder`.

[fastapi 0.165.0](https://pypi.org/project/fastapi/0.165.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

JSONフィールドの選択・除外とnullの除去。`fastapi.encoders.jsonable_encoder` を移植しました。JSON値に対し、文字列キーのinclude・exclude、exclude_none、sqlalchemy_safeを指定できます。先頭が配列なら各オブジェクトを対象とし、入れ子にもnull・SQLAlchemy用キーの規則を適用します。

ワークスペースのルートから起動

```sh
cargo run --locked -p fastapi-encoder
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"object":{"name":"Ada","city":null,"_sa_state":1},"exclude_none":true}' \
  http://127.0.0.1:8040/jsonable-encoder
```

応答例

```json
{"name":"Ada"}
```

待受先は `BIND_ADDR` で変更できます。Rustからは `fastapi_encoder::jsonable_encoder` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port fastapi-encoder` で選択できます。

[fastapi 0.165.0](https://pypi.org/project/fastapi/0.165.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)

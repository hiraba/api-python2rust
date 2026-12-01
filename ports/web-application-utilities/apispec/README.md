# apispec-operation-document

[English](#english) · [日本語](#日本語)

## English

Build an OpenAPI operation document. The reference is `apispec.APISpec.path / to_dict`. Builds OpenAPI 3.0.3 paths with GET, POST, PUT, PATCH or DELETE operations and a described 200 response.

From the workspace root

```sh
cargo run --locked -p apispec-operation-document
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"title":"Tea API","version":"1","operations":[["/teas","get","List teas","OK"]]}' \
  http://127.0.0.1:8368/operation-document
```

Example response

```json
{"paths":{"/teas":{"get":{"summary":"List teas","responses":{"200":{"description":"OK"}}}}},"info":{"title":"Tea API","version":"1"},"openapi":"3.0.3"}
```

Use `BIND_ADDR` to set the listen address or call `apispec_operation_document::operation_document` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port apispec-operation-document` to check this endpoint against Python.

[apispec 6.10.1](https://pypi.org/project/apispec/6.10.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

OpenAPIの操作定義を生成。Python原版の `apispec.APISpec.path / to_dict` に対応します。OpenAPI 3.0.3でHTTP操作の概要と200応答の説明をパスごとにまとめます。

ワークスペースのルートで起動

```sh
cargo run --locked -p apispec-operation-document
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"title":"Tea API","version":"1","operations":[["/teas","get","List teas","OK"]]}' \
  http://127.0.0.1:8368/operation-document
```

応答例

```json
{"paths":{"/teas":{"get":{"summary":"List teas","responses":{"200":{"description":"OK"}}}}},"info":{"title":"Tea API","version":"1"},"openapi":"3.0.3"}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `apispec_operation_document::operation_document` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port apispec-operation-document` を付けると単体で検証できます。

[apispec 6.10.1](https://pypi.org/project/apispec/6.10.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

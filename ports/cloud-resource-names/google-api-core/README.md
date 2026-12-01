# google-resource-path

[English](#english) · [日本語](#日本語)

## English

Expand Google API resource names. The reference is `google.api_core.path_template.expand`. Substitutes named placeholders such as `{project}` and positional `*` or `**` placeholders. Supports simple slash-separated templates with nonempty resource segments. Only `**` accepts multiple segments. Dot segments are rejected.

From the workspace root

```sh
cargo run --locked -p google-resource-path
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"template":"projects/{project}/locations/*","named":{"project":"demo"},"positional":["east"]}' \
  http://127.0.0.1:8207/expand-path
```

Example response

```json
"projects/demo/locations/east"
```

Use `BIND_ADDR` to set the listen address or call `google_resource_path::expand_path` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port google-resource-path` to check this endpoint against Python.

[google-api-core 2.44.0](https://pypi.org/project/google-api-core/2.44.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Google APIのリソース名を展開。Python原版の `google.api_core.path_template.expand` に対応します。スラッシュ区切りのテンプレートで、名前付きの変数と位置指定の*・**を展開します。各要素は空でないリソース名とし、複数区間を受け付けるのは `**` だけです。`.` と `..` は使用できません。

ワークスペースのルートで起動

```sh
cargo run --locked -p google-resource-path
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"template":"projects/{project}/locations/*","named":{"project":"demo"},"positional":["east"]}' \
  http://127.0.0.1:8207/expand-path
```

応答例

```json
"projects/demo/locations/east"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `google_resource_path::expand_path` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port google-resource-path` を付けると単体で検証できます。

[google-api-core 2.44.0](https://pypi.org/project/google-api-core/2.44.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

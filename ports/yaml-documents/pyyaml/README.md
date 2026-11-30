# pyyaml-base-load

[English](#english) · [日本語](#日本語)

## English

Read YAML documents with string-valued scalars. The reference is `yaml.load_all with BaseLoader`. Accepts block and flow collections, scalar mapping keys and multiple documents, up to 64 nested collections. Tags, anchors, aliases and complex keys are outside this subset.

From the workspace root

```sh
cargo run --locked -p pyyaml-base-load
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"yaml":"enabled: true\nitems: [01, 2]\n---\nname: 東京\n"}' \
  http://127.0.0.1:8121/load-documents
```

Example response

```json
[{"enabled":"true","items":["01","2"]},{"name":"東京"}]
```

Use `BIND_ADDR` to set the listen address or call `pyyaml_base_load::load_documents` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port pyyaml-base-load` to check this endpoint against Python.

[PyYAML 6.0.4](https://pypi.org/project/PyYAML/6.0.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

YAMLのスカラーを文字列として読み込み。Python原版の `yaml.load_all with BaseLoader` に対応します。ブロック・フロー形式、スカラーのキー、複数文書、64段までの入れ子に対応します。タグ・アンカー・エイリアス・複合キーは対象外です。

ワークスペースのルートで起動

```sh
cargo run --locked -p pyyaml-base-load
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"yaml":"enabled: true\nitems: [01, 2]\n---\nname: 東京\n"}' \
  http://127.0.0.1:8121/load-documents
```

応答例

```json
[{"enabled":"true","items":["01","2"]},{"name":"東京"}]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pyyaml_base_load::load_documents` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port pyyaml-base-load` を付けると単体で検証できます。

[PyYAML 6.0.4](https://pypi.org/project/PyYAML/6.0.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

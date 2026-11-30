# xmltodict-elements

[English](#english) · [日本語](#日本語)

## English

Convert XML elements, attributes and text to JSON. The reference is `xmltodict.parse`. Namespace-free XML uses @ for attributes and #text for mixed content. Repeated siblings become arrays. Handles up to 64 levels and excludes DTDs.

From the workspace root

```sh
cargo run --locked -p xmltodict-elements
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"xml":"<catalog lang=\"ja\"><item>茶</item><item>水</item></catalog>"}' \
  http://127.0.0.1:8122/parse-xml
```

Example response

```json
{"catalog":{"@lang":"ja","item":["茶","水"]}}
```

Use `BIND_ADDR` to set the listen address or call `xmltodict_elements::parse_xml` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port xmltodict-elements` to check this endpoint against Python.

[xmltodict 1.0.4](https://pypi.org/project/xmltodict/1.0.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

XMLの要素・属性・テキストをJSON化。Python原版の `xmltodict.parse` に対応します。名前空間のないXMLを扱い、属性には @、混在するテキストには #text を使います。同名の兄弟は配列にし、深さは64段まで、DTDは対象外です。

ワークスペースのルートで起動

```sh
cargo run --locked -p xmltodict-elements
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"xml":"<catalog lang=\"ja\"><item>茶</item><item>水</item></catalog>"}' \
  http://127.0.0.1:8122/parse-xml
```

応答例

```json
{"catalog":{"@lang":"ja","item":["茶","水"]}}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `xmltodict_elements::parse_xml` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port xmltodict-elements` を付けると単体で検証できます。

[xmltodict 1.0.4](https://pypi.org/project/xmltodict/1.0.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

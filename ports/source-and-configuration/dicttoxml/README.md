# dicttoxml-record-xml

[English](#english) · [日本語](#日本語)

## English

Serialize a flat XML record. The reference is `dicttoxml.dicttoxml`. Uses an ordered list of ASCII element names and text values, a record root and no type attributes.

From the workspace root

```sh
cargo run --locked -p dicttoxml-record-xml
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":[["tea","緑茶"],["note","A & B"]]}' \
  http://127.0.0.1:8362/record-xml
```

Example response

```json
"<?xml version=\"1.0\" encoding=\"UTF-8\" ?><record><tea>緑茶</tea><note>A &amp; B</note></record>"
```

Use `BIND_ADDR` to set the listen address or call `dicttoxml_record_xml::record_xml` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port dicttoxml-record-xml` to check this endpoint against Python.

[dicttoxml 1.7.16](https://pypi.org/project/dicttoxml/1.7.16/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

フラットなXMLレコードを生成。Python原版の `dicttoxml.dicttoxml` に対応します。順序付きのASCII要素名と文字列を受け取り、recordルートの下に型属性なしで出力します。

ワークスペースのルートで起動

```sh
cargo run --locked -p dicttoxml-record-xml
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":[["tea","緑茶"],["note","A & B"]]}' \
  http://127.0.0.1:8362/record-xml
```

応答例

```json
"<?xml version=\"1.0\" encoding=\"UTF-8\" ?><record><tea>緑茶</tea><note>A &amp; B</note></record>"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `dicttoxml_record_xml::record_xml` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port dicttoxml-record-xml` を付けると単体で検証できます。

[dicttoxml 1.7.16](https://pypi.org/project/dicttoxml/1.7.16/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# lxml-qname

[English](#english) · [日本語](#日本語)

## English

Split XML expanded names into namespace and local name. The reference is `lxml.etree.QName`. Accepts Clark notation and unqualified ASCII NCNames. Namespace strings may contain Unicode. Returns [namespace or null, local name].

From the workspace root

```sh
cargo run --locked -p lxml-qname
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"{urn:catalog}item-id"}' \
  http://127.0.0.1:8113/qname
```

Example response

```json
["urn:catalog","item-id"]
```

Use `BIND_ADDR` to set the listen address or call `lxml_qname::qname` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port lxml-qname` to check this endpoint against Python.

[lxml 6.2.1](https://pypi.org/project/lxml/6.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

XML展開名を名前空間とローカル名に分解。Python原版の `lxml.etree.QName` に対応します。Clark記法と名前空間なしのASCII NCNameを扱います。名前空間にはUnicodeも使用できます。[名前空間またはnull, ローカル名]の形で返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p lxml-qname
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"{urn:catalog}item-id"}' \
  http://127.0.0.1:8113/qname
```

応答例

```json
["urn:catalog","item-id"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `lxml_qname::qname` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port lxml-qname` を付けると単体で検証できます。

[lxml 6.2.1](https://pypi.org/project/lxml/6.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

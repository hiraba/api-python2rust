# html5lib-serialize-element

[English](#english) · [日本語](#日本語)

## English

Serialize HTML5 text and attributes. The reference is `html5lib.serializer.HTMLSerializer.render`. Renders one non-void p, div or span element with ordered attributes, double quotes and a text node.

From the workspace root

```sh
cargo run --locked -p html5lib-serialize-element
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"tag":"p","attributes":[["title","A & \"B\""]],"text":"tea < milk"}' \
  http://127.0.0.1:8326/serialize-element
```

Example response

```json
"<p title=\"A &amp; &quot;B&quot;\">tea &lt; milk</p>"
```

Use `BIND_ADDR` to set the listen address or call `html5lib_serialize_element::serialize_element` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port html5lib-serialize-element` to check this endpoint against Python.

[html5lib 1.1](https://pypi.org/project/html5lib/1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

HTML5要素をシリアライズ。Python原版の `html5lib.serializer.HTMLSerializer.render` に対応します。p・div・spanの属性順を維持し、二重引用符を使用してテキストノードを書き出します。

ワークスペースのルートで起動

```sh
cargo run --locked -p html5lib-serialize-element
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"tag":"p","attributes":[["title","A & \"B\""]],"text":"tea < milk"}' \
  http://127.0.0.1:8326/serialize-element
```

応答例

```json
"<p title=\"A &amp; &quot;B&quot;\">tea &lt; milk</p>"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `html5lib_serialize_element::serialize_element` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port html5lib-serialize-element` を付けると単体で検証できます。

[html5lib 1.1](https://pypi.org/project/html5lib/1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

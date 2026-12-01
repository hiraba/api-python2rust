# cssselect-selector-xpath

[English](#english) · [日本語](#日本語)

## English

Translate simple CSS selectors to XPath. The reference is `cssselect.GenericTranslator.css_to_xpath`. Supports ASCII tag, id and class selectors and direct-child chains.

From the workspace root

```sh
cargo run --locked -p cssselect-selector-xpath
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"selector":"div#main > span.note"}' \
  http://127.0.0.1:8328/selector-xpath
```

Example response

```json
"descendant-or-self::div[@id = 'main']/span[@class and contains(@class, 'note') and contains(concat(' ', normalize-space(@class), ' '), ' note ')]"
```

Use `BIND_ADDR` to set the listen address or call `cssselect_selector_xpath::selector_xpath` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port cssselect-selector-xpath` to check this endpoint against Python.

[cssselect 1.6.0](https://pypi.org/project/cssselect/1.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

CSSセレクタをXPathに変換。Python原版の `cssselect.GenericTranslator.css_to_xpath` に対応します。ASCIIのタグ・ID・クラスと直下の子を表す結合子を扱います。

ワークスペースのルートで起動

```sh
cargo run --locked -p cssselect-selector-xpath
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"selector":"div#main > span.note"}' \
  http://127.0.0.1:8328/selector-xpath
```

応答例

```json
"descendant-or-self::div[@id = 'main']/span[@class and contains(@class, 'note') and contains(concat(' ', normalize-space(@class), ' '), ' note ')]"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `cssselect_selector_xpath::selector_xpath` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port cssselect-selector-xpath` を付けると単体で検証できます。

[cssselect 1.6.0](https://pypi.org/project/cssselect/1.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

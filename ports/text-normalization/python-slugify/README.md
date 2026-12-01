# slugify-ascii-words

[English](#english) · [日本語](#日本語)

## English

Build ASCII word slugs. The reference is `slugify.slugify`. Accepts ASCII letters, digits, whitespace and hyphens, with lowercasing, stopwords and a maximum character length.

From the workspace root

```sh
cargo run --locked -p slugify-ascii-words
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"The  Quick -- Brown Fox","stopwords":["the"],"max_length":12}' \
  http://127.0.0.1:8266/ascii-words
```

Example response

```json
"quick-brown"
```

Use `BIND_ADDR` to set the listen address or call `slugify_ascii_words::ascii_words` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port slugify-ascii-words` to check this endpoint against Python.

[python-slugify 9.2.0](https://pypi.org/project/python-slugify/9.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ASCII単語のスラッグを生成。Python原版の `slugify.slugify` に対応します。ASCII英数字・空白・ハイフンに対応し、除外語と最大長を指定できます。

ワークスペースのルートで起動

```sh
cargo run --locked -p slugify-ascii-words
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"The  Quick -- Brown Fox","stopwords":["the"],"max_length":12}' \
  http://127.0.0.1:8266/ascii-words
```

応答例

```json
"quick-brown"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `slugify_ascii_words::ascii_words` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port slugify-ascii-words` を付けると単体で検証できます。

[python-slugify 9.2.0](https://pypi.org/project/python-slugify/9.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

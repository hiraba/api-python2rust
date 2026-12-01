# textwrap3-wrap-words

[English](#english) · [日本語](#日本語)

## English

Wrap prose to a column width. The reference is `textwrap3.wrap`. Wraps single-space-separated ASCII words and breaks long words. Hyphenated words and other whitespace are outside this API.

From the workspace root

```sh
cargo run --locked -p textwrap3-wrap-words
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"one two three","width":7}' \
  http://127.0.0.1:8299/wrap-words
```

Example response

```json
["one two","three"]
```

Use `BIND_ADDR` to set the listen address or call `textwrap3_wrap_words::wrap_words` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port textwrap3-wrap-words` to check this endpoint against Python.

[textwrap3 0.9.2](https://pypi.org/project/textwrap3/0.9.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

英文を指定幅で折り返す。Python原版の `textwrap3.wrap` に対応します。半角空白で区切ったASCII英数字の単語を処理し、幅を超える単語も折り返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p textwrap3-wrap-words
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"one two three","width":7}' \
  http://127.0.0.1:8299/wrap-words
```

応答例

```json
["one two","three"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `textwrap3_wrap_words::wrap_words` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port textwrap3-wrap-words` を付けると単体で検証できます。

[textwrap3 0.9.2](https://pypi.org/project/textwrap3/0.9.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

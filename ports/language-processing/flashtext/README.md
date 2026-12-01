# flashtext-keyword-spans

[English](#english) · [日本語](#日本語)

## English

Extract keyword spans. The reference is `flashtext.KeywordProcessor.extract_keywords`. Performs ASCII case-insensitive, whole-word, longest-match extraction for phrases made of letters, digits, underscores and spaces. End offsets are exclusive.

From the workspace root

```sh
cargo run --locked -p flashtext-keyword-spans
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"keywords":{"tea":"T","green tea":"GT"},"text":"GREEN tea, teatime and tea."}' \
  http://127.0.0.1:8397/keyword-spans
```

Example response

```json
[["GT",0,9],["T",23,26]]
```

Use `BIND_ADDR` to set the listen address or call `flashtext_keyword_spans::keyword_spans` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port flashtext-keyword-spans` to check this endpoint against Python.

[flashtext 2.7](https://pypi.org/project/flashtext/2.7/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

キーワードと一致位置を抽出。Python原版の `flashtext.KeywordProcessor.extract_keywords` に対応します。英数字・アンダースコア・空白の語句を、ASCIIの大小文字を区別せず単語単位で最長一致させます。終端は含みません。

ワークスペースのルートで起動

```sh
cargo run --locked -p flashtext-keyword-spans
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"keywords":{"tea":"T","green tea":"GT"},"text":"GREEN tea, teatime and tea."}' \
  http://127.0.0.1:8397/keyword-spans
```

応答例

```json
[["GT",0,9],["T",23,26]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `flashtext_keyword_spans::keyword_spans` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port flashtext-keyword-spans` を付けると単体で検証できます。

[flashtext 2.7](https://pypi.org/project/flashtext/2.7/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

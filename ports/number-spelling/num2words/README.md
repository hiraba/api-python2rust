# num2words-english

[English](#english) · [日本語](#日本語)

## English

Spell English cardinal integers. The reference is `num2words.num2words`. Spells integers from −999999999 to 999999999 with British English conjunctions, hyphens and punctuation.

From the workspace root

```sh
cargo run --locked -p num2words-english
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"number":123045}' \
  http://127.0.0.1:8190/english-cardinal
```

Example response

```json
"one hundred and twenty-three thousand and forty-five"
```

Use `BIND_ADDR` to set the listen address or call `num2words_english::english_cardinal` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port num2words-english` to check this endpoint against Python.

[num2words 0.5.14](https://pypi.org/project/num2words/0.5.14/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

整数を英語の基数詞に変換。Python原版の `num2words.num2words` に対応します。−999999999〜999999999の整数を英国式のand・ハイフン・句読点を使う英語表記に変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p num2words-english
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"number":123045}' \
  http://127.0.0.1:8190/english-cardinal
```

応答例

```json
"one hundred and twenty-three thousand and forty-five"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `num2words_english::english_cardinal` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port num2words-english` を付けると単体で検証できます。

[num2words 0.5.14](https://pypi.org/project/num2words/0.5.14/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

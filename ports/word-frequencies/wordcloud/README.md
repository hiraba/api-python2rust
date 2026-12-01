# wordcloud-frequencies

[English](#english) · [日本語](#日本語)

## English

Count word frequencies with canonical capitalization. The reference is `wordcloud.tokenization.process_tokens`. Counts ASCII tokens with normalize_plurals disabled. The first spelling wins ties for most frequent capitalization.

From the workspace root

```sh
cargo run --locked -p wordcloud-frequencies
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"words":["Rust","rust","Rust","ports"]}' \
  http://127.0.0.1:8160/word-counts
```

Example response

```json
{"Rust":3,"ports":1}
```

Use `BIND_ADDR` to set the listen address or call `wordcloud_frequencies::word_counts` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port wordcloud-frequencies` to check this endpoint against Python.

[wordcloud 1.9.6](https://pypi.org/project/wordcloud/1.9.6/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

代表的な大文字小文字表記で単語を集計。Python原版の `wordcloud.tokenization.process_tokens` に対応します。ASCIIトークンを複数形の統合を無効にして集計し、最多表記が同数なら先に現れた表記を使います。

ワークスペースのルートで起動

```sh
cargo run --locked -p wordcloud-frequencies
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"words":["Rust","rust","Rust","ports"]}' \
  http://127.0.0.1:8160/word-counts
```

応答例

```json
{"Rust":3,"ports":1}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `wordcloud_frequencies::word_counts` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port wordcloud-frequencies` を付けると単体で検証できます。

[wordcloud 1.9.6](https://pypi.org/project/wordcloud/1.9.6/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

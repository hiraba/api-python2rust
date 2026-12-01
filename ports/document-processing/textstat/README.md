# textstat-word-count

[English](#english) · [日本語](#日本語)

## English

Count words with punctuation retained. The reference is `textstat.lexicon_count`. Counts whitespace-delimited tokens with textstat's removepunct option disabled.

From the workspace root

```sh
cargo run --locked -p textstat-word-count
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"tea, milk & bread"}' \
  http://127.0.0.1:8332/word-count
```

Example response

```json
4
```

Use `BIND_ADDR` to set the listen address or call `textstat_word_count::word_count` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port textstat-word-count` to check this endpoint against Python.

[textstat 0.7.13](https://pypi.org/project/textstat/0.7.13/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

句読点を保持して単語を数える。Python原版の `textstat.lexicon_count` に対応します。textstatのremovepunctを無効にし、空白で区切られたトークン数を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p textstat-word-count
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"tea, milk & bread"}' \
  http://127.0.0.1:8332/word-count
```

応答例

```json
4
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `textstat_word_count::word_count` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port textstat-word-count` を付けると単体で検証できます。

[textstat 0.7.13](https://pypi.org/project/textstat/0.7.13/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

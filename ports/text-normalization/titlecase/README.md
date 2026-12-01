# titlecase-words

[English](#english) · [日本語](#日本語)

## English

Apply title casing to lowercase English words. The reference is `titlecase.titlecase`. Handles lowercase ASCII words separated by single spaces, including first, last and internal small words.

From the workspace root

```sh
cargo run --locked -p titlecase-words
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"a tale of two cities"}' \
  http://127.0.0.1:8267/words
```

Example response

```json
"A Tale of Two Cities"
```

Use `BIND_ADDR` to set the listen address or call `titlecase_words::words` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port titlecase-words` to check this endpoint against Python.

[titlecase 2.4.1](https://pypi.org/project/titlecase/2.4.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

英語の小文字の単語列をタイトルケースに変換。Python原版の `titlecase.titlecase` に対応します。小文字のASCII単語を半角空白で区切った入力に対応し、先頭・末尾・途中の短い単語を処理します。

ワークスペースのルートで起動

```sh
cargo run --locked -p titlecase-words
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"a tale of two cities"}' \
  http://127.0.0.1:8267/words
```

応答例

```json
"A Tale of Two Cities"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `titlecase_words::words` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port titlecase-words` を付けると単体で検証できます。

[titlecase 2.4.1](https://pypi.org/project/titlecase/2.4.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

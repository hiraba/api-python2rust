# jiwer-word-error

[English](#english) · [日本語](#日本語)

## English

Calculate word error rate. The reference is `jiwer.wer`. Computes case-sensitive edit distance over space-separated single utterances with up to 2048 words per side. An empty reference counts insertions.

From the workspace root

```sh
cargo run --locked -p jiwer-word-error
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"reference":"we saw three birds","hypothesis":"we saw birds"}' \
  http://127.0.0.1:8172/word-error-rate
```

Example response

```json
0.25
```

Use `BIND_ADDR` to set the listen address or call `jiwer_word_error::word_error_rate` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port jiwer-word-error` to check this endpoint against Python.

[jiwer 4.0.0](https://pypi.org/project/jiwer/4.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

音声認識の単語誤り率を計算。Python原版の `jiwer.wer` に対応します。スペース区切りの発話を大文字小文字を区別して比較します。各2048語までで、参照文が空なら挿入語数を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p jiwer-word-error
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"reference":"we saw three birds","hypothesis":"we saw birds"}' \
  http://127.0.0.1:8172/word-error-rate
```

応答例

```json
0.25
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `jiwer_word_error::word_error_rate` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port jiwer-word-error` を付けると単体で検証できます。

[jiwer 4.0.0](https://pypi.org/project/jiwer/4.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

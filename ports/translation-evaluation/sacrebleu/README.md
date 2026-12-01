# sacrebleu-sentence

[English](#english) · [日本語](#日本語)

## English

Score a translation with sentence BLEU. The reference is `sacrebleu.sentence_bleu`. Uses one reference, case-sensitive whitespace tokenization, effective order up to four and exponential smoothing. Accepts up to 8192 words per sentence.

From the workspace root

```sh
cargo run --locked -p sacrebleu-sentence
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"hypothesis":"the blue bird","reference":"the small blue bird"}' \
  http://127.0.0.1:8218/sentence-bleu
```

Example response

```json
45.13864405503391
```

Use `BIND_ADDR` to set the listen address or call `sacrebleu_sentence::sentence_bleu` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port sacrebleu-sentence` to check this endpoint against Python.

[sacrebleu 2.6.0](https://pypi.org/project/sacrebleu/2.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

翻訳候補を文単位のBLEUで評価。Python原版の `sacrebleu.sentence_bleu` に対応します。参照訳1件と訳文を大小文字を区別して空白で分割し、最大4-gram・有効次数・指数平滑化で採点します。各8192語までです。

ワークスペースのルートで起動

```sh
cargo run --locked -p sacrebleu-sentence
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"hypothesis":"the blue bird","reference":"the small blue bird"}' \
  http://127.0.0.1:8218/sentence-bleu
```

応答例

```json
45.13864405503391
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `sacrebleu_sentence::sentence_bleu` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port sacrebleu-sentence` を付けると単体で検証できます。

[sacrebleu 2.6.0](https://pypi.org/project/sacrebleu/2.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

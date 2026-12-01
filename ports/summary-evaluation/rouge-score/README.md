# rouge-l-score

[English](#english) · [日本語](#日本語)

## English

Score summaries with ROUGE-L. The reference is `rouge_score.rouge_scorer.RougeScorer.score`. Computes the unstemmed ROUGE-L F measure with lowercase ASCII alphanumeric tokens. Each text supports up to 2048 tokens.

From the workspace root

```sh
cargo run --locked -p rouge-l-score
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"target":"a small red boat","prediction":"a red boat"}' \
  http://127.0.0.1:8171/rouge-l
```

Example response

```json
0.8571428571428571
```

Use `BIND_ADDR` to set the listen address or call `rouge_l_score::rouge_l` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port rouge-l-score` to check this endpoint against Python.

[rouge-score 0.1.2](https://pypi.org/project/rouge-score/0.1.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

要約をROUGE-Lで評価。Python原版の `rouge_score.rouge_scorer.RougeScorer.score` に対応します。英数字トークンを小文字にそろえて、ステミングなしでROUGE-LのF値を求めます。各テキストは2048トークンまでです。

ワークスペースのルートで起動

```sh
cargo run --locked -p rouge-l-score
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"target":"a small red boat","prediction":"a red boat"}' \
  http://127.0.0.1:8171/rouge-l
```

応答例

```json
0.8571428571428571
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `rouge_l_score::rouge_l` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port rouge-l-score` を付けると単体で検証できます。

[rouge-score 0.1.2](https://pypi.org/project/rouge-score/0.1.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

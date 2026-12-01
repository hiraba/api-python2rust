# hmmlearn-log-likelihood

[English](#english) · [日本語](#日本語)

## English

Score a categorical hidden Markov model. The reference is `hmmlearn.hmm.CategoricalHMM.score`. Uses scaled forward recursion on normalized start, transition and emission probabilities for a nonempty observation sequence of positive likelihood.

From the workspace root

```sh
cargo run --locked -p hmmlearn-log-likelihood
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"start":[0.6,0.4],"transition":[[0.7,0.3],[0.4,0.6]],"emission":[[0.8,0.2],[0.1,0.9]],"observations":[0,1,1]}' \
  http://127.0.0.1:8277/log-likelihood
```

Example response

```json
-2.098763004754089
```

Use `BIND_ADDR` to set the listen address or call `hmmlearn_log_likelihood::log_likelihood` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port hmmlearn-log-likelihood` to check this endpoint against Python.

[hmmlearn 0.3.3](https://pypi.org/project/hmmlearn/0.3.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

カテゴリHMMの観測列の対数尤度を計算。Python原版の `hmmlearn.hmm.CategoricalHMM.score` に対応します。正規化された初期・遷移・出力確率を受け取り、正の尤度を持つ観測列をスケーリング付き前向き法で評価します。

ワークスペースのルートで起動

```sh
cargo run --locked -p hmmlearn-log-likelihood
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"start":[0.6,0.4],"transition":[[0.7,0.3],[0.4,0.6]],"emission":[[0.8,0.2],[0.1,0.9]],"observations":[0,1,1]}' \
  http://127.0.0.1:8277/log-likelihood
```

応答例

```json
-2.098763004754089
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `hmmlearn_log_likelihood::log_likelihood` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port hmmlearn-log-likelihood` を付けると単体で検証できます。

[hmmlearn 0.3.3](https://pypi.org/project/hmmlearn/0.3.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# bm25-okapi

[English](#english) · [日本語](#日本語)

## English

Score tokenized documents with BM25 Okapi. The reference is `rank_bm25.BM25Okapi.get_scores`. Uses default k1, b and epsilon on an ordered corpus with at least one token. Repeated query terms contribute repeatedly.

From the workspace root

```sh
cargo run --locked -p bm25-okapi
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"corpus":[["rust"],["python"],["linux"]],"query":["rust"]}' \
  http://127.0.0.1:8193/bm25-scores
```

Example response

```json
[0.5108256237659907,0.0,0.0]
```

Use `BIND_ADDR` to set the listen address or call `bm25_okapi::bm25_scores` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port bm25-okapi` to check this endpoint against Python.

[rank-bm25 0.2.2](https://pypi.org/project/rank-bm25/0.2.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

トークン化した文書をBM25 Okapiで採点。Python原版の `rank_bm25.BM25Okapi.get_scores` に対応します。少なくとも1語を含むコーパスに標準のk1・b・epsilonを適用し、入力文書順でスコアを返します。同じ検索語の重複も考慮します。

ワークスペースのルートで起動

```sh
cargo run --locked -p bm25-okapi
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"corpus":[["rust"],["python"],["linux"]],"query":["rust"]}' \
  http://127.0.0.1:8193/bm25-scores
```

応答例

```json
[0.5108256237659907,0.0,0.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `bm25_okapi::bm25_scores` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port bm25-okapi` を付けると単体で検証できます。

[rank-bm25 0.2.2](https://pypi.org/project/rank-bm25/0.2.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

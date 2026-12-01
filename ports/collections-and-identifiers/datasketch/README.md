# datasketch-minhash-similarity

[English](#english) · [日本語](#日本語)

## English

Compare two MinHash signatures. The reference is `datasketch.MinHash.jaccard`. Estimates Jaccard similarity from the fraction of equal slots in nonempty, same-length signatures created with the same seed.

From the workspace root

```sh
cargo run --locked -p datasketch-minhash-similarity
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"left":[2,8,4,1],"right":[2,3,4,7]}' \
  http://127.0.0.1:8388/minhash-similarity
```

Example response

```json
0.5
```

Use `BIND_ADDR` to set the listen address or call `datasketch_minhash_similarity::minhash_similarity` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port datasketch-minhash-similarity` to check this endpoint against Python.

[datasketch 2.0.0](https://pypi.org/project/datasketch/2.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

MinHash署名の類似度を計算。Python原版の `datasketch.MinHash.jaccard` に対応します。同じシードで作成した同じ長さの非空署名から、位置ごとの一致率を求めます。

ワークスペースのルートで起動

```sh
cargo run --locked -p datasketch-minhash-similarity
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"left":[2,8,4,1],"right":[2,3,4,7]}' \
  http://127.0.0.1:8388/minhash-similarity
```

応答例

```json
0.5
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `datasketch_minhash_similarity::minhash_similarity` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port datasketch-minhash-similarity` を付けると単体で検証できます。

[datasketch 2.0.0](https://pypi.org/project/datasketch/2.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

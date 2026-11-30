# gensim-cossim

[English](#english) · [日本語](#日本語)

## English

Compute cosine similarity of sparse feature vectors. The reference is `gensim.matutils.cossim`. Each vector is a list of feature-ID and weight pairs. Repeated IDs use the last value. Empty vectors return zero. Nonempty vectors require a positive norm.

From the workspace root

```sh
cargo run --locked -p gensim-cossim
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"a":[[0,1],[4,2]],"b":[[4,2],[9,1]]}' \
  http://127.0.0.1:8090/cosine
```

Example response

```json
0.7999999999999998
```

Use `BIND_ADDR` to set the listen address or call `gensim_cossim::cosine` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port gensim-cossim` to check this endpoint against Python.

[gensim 4.4.0](https://pypi.org/project/gensim/4.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

疎な特徴ベクトルのコサイン類似度。Python原版の `gensim.matutils.cossim` に対応します。各ベクトルを特徴IDと重みのペアで表します。同一IDでは最後の値を使い、空ベクトルでは0を返し、空でない場合は正のノルムが必要です。

ワークスペースのルートで起動

```sh
cargo run --locked -p gensim-cossim
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"a":[[0,1],[4,2]],"b":[[4,2],[9,1]]}' \
  http://127.0.0.1:8090/cosine
```

応答例

```json
0.7999999999999998
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `gensim_cossim::cosine` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port gensim-cossim` を付けると単体で検証できます。

[gensim 4.4.0](https://pypi.org/project/gensim/4.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

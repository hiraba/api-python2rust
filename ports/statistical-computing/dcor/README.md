# dcor-distance-covariance

[English](#english) · [日本語](#日本語)

## English

Calculate squared distance covariance. The reference is `dcor.distance_covariance_sqr`. Computes the biased empirical squared distance covariance of two equal-length univariate samples, up to 2048 pairs.

From the workspace root

```sh
cargo run --locked -p dcor-distance-covariance
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"x":[1,2,4,3],"y":[0,3,1,2]}' \
  http://127.0.0.1:8343/distance-covariance
```

Example response

```json
0.4375
```

Use `BIND_ADDR` to set the listen address or call `dcor_distance_covariance::distance_covariance` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port dcor-distance-covariance` to check this endpoint against Python.

[dcor 0.7](https://pypi.org/project/dcor/0.7/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

距離共分散の二乗を算出。Python原版の `dcor.distance_covariance_sqr` に対応します。同じ長さの1次元標本を二重中心化し、経験距離共分散の二乗を求めます。最大2048組に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p dcor-distance-covariance
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"x":[1,2,4,3],"y":[0,3,1,2]}' \
  http://127.0.0.1:8343/distance-covariance
```

応答例

```json
0.4375
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `dcor_distance_covariance::distance_covariance` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port dcor-distance-covariance` を付けると単体で検証できます。

[dcor 0.7](https://pypi.org/project/dcor/0.7/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

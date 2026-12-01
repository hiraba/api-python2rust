# corner-sample-quantiles

[English](#english) · [日本語](#日本語)

## English

Compute weighted sample quantiles. The reference is `corner.quantile`. Interpolates sorted samples using corner's normalized cumulative weights, excluding the final weight. Positive weights are required.

From the workspace root

```sh
cargo run --locked -p corner-sample-quantiles
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"samples":[4,1,8],"weights":[2,1,3],"quantiles":[0,0.5,1]}' \
  http://127.0.0.1:8338/sample-quantiles
```

Example response

```json
[1.0,5.0,8.0]
```

Use `BIND_ADDR` to set the listen address or call `corner_sample_quantiles::sample_quantiles` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port corner-sample-quantiles` to check this endpoint against Python.

[corner 2.3.0](https://pypi.org/project/corner/2.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

重み付き分位点を計算。Python原版の `corner.quantile` に対応します。最後の重みを除いた累積値を正規化し、原版の方式で線形補間します。正の重みを受け取ります。

ワークスペースのルートで起動

```sh
cargo run --locked -p corner-sample-quantiles
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"samples":[4,1,8],"weights":[2,1,3],"quantiles":[0,0.5,1]}' \
  http://127.0.0.1:8338/sample-quantiles
```

応答例

```json
[1.0,5.0,8.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `corner_sample_quantiles::sample_quantiles` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port corner-sample-quantiles` を付けると単体で検証できます。

[corner 2.3.0](https://pypi.org/project/corner/2.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

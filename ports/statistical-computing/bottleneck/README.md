# bottleneck-moving-mean

[English](#english) · [日本語](#日本語)

## English

Compute trailing moving averages. The reference is `bottleneck.move_mean`. Nulls represent missing values. min_count controls how many observations are needed for each window.

From the workspace root

```sh
cargo run --locked -p bottleneck-moving-mean
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[1,null,3,5],"window":2,"min_count":1}' \
  http://127.0.0.1:8340/moving-mean
```

Example response

```json
[1.0,1.0,3.0,4.0]
```

Use `BIND_ADDR` to set the listen address or call `bottleneck_moving_mean::moving_mean` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port bottleneck-moving-mean` to check this endpoint against Python.

[bottleneck 1.6.1](https://pypi.org/project/bottleneck/1.6.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

移動平均を計算。Python原版の `bottleneck.move_mean` に対応します。nullを欠損値として扱い、窓ごとに必要な有効観測数を指定できます。

ワークスペースのルートで起動

```sh
cargo run --locked -p bottleneck-moving-mean
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[1,null,3,5],"window":2,"min_count":1}' \
  http://127.0.0.1:8340/moving-mean
```

応答例

```json
[1.0,1.0,3.0,4.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `bottleneck_moving_mean::moving_mean` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port bottleneck-moving-mean` を付けると単体で検証できます。

[bottleneck 1.6.1](https://pypi.org/project/bottleneck/1.6.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

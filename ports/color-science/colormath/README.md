# colormath-delta-e

[English](#english) · [日本語](#日本語)

## English

Measure CIE76 color differences. The reference is `colormath.color_diff_matrix.delta_e_cie1976`. Computes Euclidean differences from a reference CIELAB triple to a batch of samples.

From the workspace root

```sh
cargo run --locked -p colormath-delta-e
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"reference":[50,2,-3],"samples":[[50,2,-3],[53,6,-3]]}' \
  http://127.0.0.1:8288/delta-e
```

Example response

```json
[0.0,5.0]
```

Use `BIND_ADDR` to set the listen address or call `colormath_delta_e::delta_e` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port colormath-delta-e` to check this endpoint against Python.

[colormath 3.0.0](https://pypi.org/project/colormath/3.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

CIE76色差を計算。Python原版の `colormath.color_diff_matrix.delta_e_cie1976` に対応します。基準のCIELAB三つ組と複数の色サンプル間のユークリッド距離を求めます。

ワークスペースのルートで起動

```sh
cargo run --locked -p colormath-delta-e
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"reference":[50,2,-3],"samples":[[50,2,-3],[53,6,-3]]}' \
  http://127.0.0.1:8288/delta-e
```

応答例

```json
[0.0,5.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `colormath_delta_e::delta_e` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port colormath-delta-e` を付けると単体で検証できます。

[colormath 3.0.0](https://pypi.org/project/colormath/3.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

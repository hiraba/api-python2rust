# xarray-diff

[English](#english) · [日本語](#日本語)

## English

Compute successive differences along one dimension. The reference is `xarray.DataArray.diff`. Returns float64 values for a one-dimensional unlabelled array. The work limit is four million subtractions.

From the workspace root

```sh
cargo run --locked -p xarray-diff
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[1,4,9,16],"order":2}' \
  http://127.0.0.1:8067/diff
```

Example response

```json
[2.0,2.0]
```

Use `BIND_ADDR` to set the listen address or call `xarray_diff::diff` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port xarray-diff` to check this endpoint against Python.

[xarray 2026.9.0](https://pypi.org/project/xarray/2026.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

1次元配列の反復差分。Python原版の `xarray.DataArray.diff` に対応します。座標ラベルのない1次元配列を対象に倍精度の差分値を返します。減算は最大400万回です。

ワークスペースのルートで起動

```sh
cargo run --locked -p xarray-diff
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[1,4,9,16],"order":2}' \
  http://127.0.0.1:8067/diff
```

応答例

```json
[2.0,2.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `xarray_diff::diff` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port xarray-diff` を付けると単体で検証できます。

[xarray 2026.9.0](https://pypi.org/project/xarray/2026.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

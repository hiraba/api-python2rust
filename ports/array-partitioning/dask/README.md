# dask-chunks

[English](#english) · [日本語](#日本語)

## English

Plan regular chunks for multidimensional arrays. The reference is `dask.array.core.normalize_chunks`. One integer chunk size per dimension. Positive sizes split the axis, -1 keeps the entire axis. The result may contain up to one million sizes.

From the workspace root

```sh
cargo run --locked -p dask-chunks
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"shape":[7,4],"chunks":[3,-1]}' \
  http://127.0.0.1:8071/normalize-chunks
```

Example response

```json
[[3,3,1],[4]]
```

Use `BIND_ADDR` to set the listen address or call `dask_chunks::normalize_chunks` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port dask-chunks` to check this endpoint against Python.

[dask 2026.11.0](https://pypi.org/project/dask/2026.11.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

多次元配列のチャンクサイズを算出。Python原版の `dask.array.core.normalize_chunks` に対応します。軸ごとに整数サイズを指定します。正数はその幅で分割し、-1は軸全体を保持します。出力は最大100万個です。

ワークスペースのルートで起動

```sh
cargo run --locked -p dask-chunks
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"shape":[7,4],"chunks":[3,-1]}' \
  http://127.0.0.1:8071/normalize-chunks
```

応答例

```json
[[3,3,1],[4]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `dask_chunks::normalize_chunks` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port dask-chunks` を付けると単体で検証できます。

[dask 2026.11.0](https://pypi.org/project/dask/2026.11.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

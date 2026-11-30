# statsmodels-lagmat

[English](#english) · [日本語](#日本語)

## English

Build regression matrices of lagged observations. The reference is `statsmodels.tsa.tsatools.lagmat`. One numeric series with the original column included. Choose forward, backward, both or none trimming. Output is limited to one million cells.

From the workspace root

```sh
cargo run --locked -p statsmodels-lagmat
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[10,20,30,40],"maxlag":2,"trim":"both"}' \
  http://127.0.0.1:8070/lagmat
```

Example response

```json
[[30.0,20.0,10.0],[40.0,30.0,20.0]]
```

Use `BIND_ADDR` to set the listen address or call `statsmodels_lagmat::lagmat` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port statsmodels-lagmat` to check this endpoint against Python.

[statsmodels 0.15.0](https://pypi.org/project/statsmodels/0.15.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

時系列回帰用のラグ行列。Python原版の `statsmodels.tsa.tsatools.lagmat` に対応します。1変量の数列で元の観測列を含めます。端の処理はforward、backward、both、noneから選択でき、結果は最大100万セルです。

ワークスペースのルートで起動

```sh
cargo run --locked -p statsmodels-lagmat
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[10,20,30,40],"maxlag":2,"trim":"both"}' \
  http://127.0.0.1:8070/lagmat
```

応答例

```json
[[30.0,20.0,10.0],[40.0,30.0,20.0]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `statsmodels_lagmat::lagmat` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port statsmodels-lagmat` を付けると単体で検証できます。

[statsmodels 0.15.0](https://pypi.org/project/statsmodels/0.15.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

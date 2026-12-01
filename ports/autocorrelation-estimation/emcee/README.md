# emcee-autocorrelation

[English](#english) · [日本語](#日本語)

## English

Estimate normalized sample autocorrelation. The reference is `emcee.autocorr.function_1d`. Returns one coefficient per lag from a nonconstant series of 2–2048 finite samples. Uses the centered, zero-padded correlation convention of emcee.

From the workspace root

```sh
cargo run --locked -p emcee-autocorrelation
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"samples":[1,2,3,4]}' \
  http://127.0.0.1:8226/autocorrelation
```

Example response

```json
[1.0,0.24999999999999994,-0.3,-0.45]
```

Use `BIND_ADDR` to set the listen address or call `emcee_autocorrelation::autocorrelation` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port emcee-autocorrelation` to check this endpoint against Python.

[emcee 3.1.6](https://pypi.org/project/emcee/3.1.6/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

標本の自己相関を推定。Python原版の `emcee.autocorr.function_1d` に対応します。2〜2048個の有限値からなる非定数系列について、平均を引き、ゼロパディングに相当する各ラグの自己相関係数を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p emcee-autocorrelation
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"samples":[1,2,3,4]}' \
  http://127.0.0.1:8226/autocorrelation
```

応答例

```json
[1.0,0.24999999999999994,-0.3,-0.45]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `emcee_autocorrelation::autocorrelation` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port emcee-autocorrelation` を付けると単体で検証できます。

[emcee 3.1.6](https://pypi.org/project/emcee/3.1.6/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

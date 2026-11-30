# pywavelets-haar

[English](#english) · [日本語](#日本語)

## English

Single-level Haar wavelet approximation and detail coefficients. `pywt.dwt` is the Python reference. Use a nonempty 1-D array of finite real numbers. For an unpaired final sample the supported modes are symmetric (default), periodization, periodic and zero. Return approximation and detail arrays in PyWavelets order.

From the workspace root

```sh
cargo run --locked -p pywavelets-haar
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"signal":[1,2,3,4,5],"mode":"symmetric"}' \
  http://127.0.0.1:8053/dwt
```

Example response

```json
{"approximation":[2.121320343559643,4.949747468305834,7.0710678118654755],"detail":[-0.7071067811865476,-0.7071067811865475,0.0]}
```

Use `BIND_ADDR` to change the listener or call `pywavelets_haar::dwt` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port pywavelets-haar`.

[PyWavelets 1.10.0](https://pypi.org/project/PyWavelets/1.10.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

Haarウェーブレットによる1段の近似係数・詳細係数。`pywt.dwt` を移植しました。空でない1次元の有限実数配列を指定します。奇数長の末尾を扱う境界モードはsymmetric（既定）・periodization・periodic・zeroです。近似係数と詳細係数を原版の順序で返します。

ワークスペースのルートから起動

```sh
cargo run --locked -p pywavelets-haar
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"signal":[1,2,3,4,5],"mode":"symmetric"}' \
  http://127.0.0.1:8053/dwt
```

応答例

```json
{"approximation":[2.121320343559643,4.949747468305834,7.0710678118654755],"detail":[-0.7071067811865476,-0.7071067811865475,0.0]}
```

待受先は `BIND_ADDR` で変更できます。Rustからは `pywavelets_haar::dwt` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port pywavelets-haar` で選択できます。

[PyWavelets 1.10.0](https://pypi.org/project/PyWavelets/1.10.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)

# librosa-mel

[English](#english) · [日本語](#日本語)

## English

Convert frequencies to Slaney or HTK mel units. The reference is `librosa.hz_to_mel`. Processes nonnegative frequencies in hertz using either mel convention.

From the workspace root

```sh
cargo run --locked -p librosa-mel
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"hz":[0,100,1000,6400],"htk":false}' \
  http://127.0.0.1:8091/hz-to-mel
```

Example response

```json
[0.0,1.5,14.999999999999998,42.0]
```

Use `BIND_ADDR` to set the listen address or call `librosa_mel::hz_to_mel` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port librosa-mel` to check this endpoint against Python.

[librosa 1.0.1](https://pypi.org/project/librosa/1.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

周波数をSlaney・HTKのメル尺度へ変換。Python原版の `librosa.hz_to_mel` に対応します。非負の周波数をHzで指定し、2種類のメル尺度のいずれかへ変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p librosa-mel
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"hz":[0,100,1000,6400],"htk":false}' \
  http://127.0.0.1:8091/hz-to-mel
```

応答例

```json
[0.0,1.5,14.999999999999998,42.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `librosa_mel::hz_to_mel` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port librosa-mel` を付けると単体で検証できます。

[librosa 1.0.1](https://pypi.org/project/librosa/1.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

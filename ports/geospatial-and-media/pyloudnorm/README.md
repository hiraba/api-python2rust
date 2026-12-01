# pyloudnorm-peak-normalize

[English](#english) · [日本語](#日本語)

## English

Normalize audio sample peaks. The reference is `pyloudnorm.normalize.peak`. Applies a target peak in dBFS to a nonempty mono vector with a nonzero peak.

From the workspace root

```sh
cargo run --locked -p pyloudnorm-peak-normalize
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"samples":[0.25,-0.5,0],"target_db":-6}' \
  http://127.0.0.1:8351/peak-normalize
```

Example response

```json
[0.2505936168136361,-0.5011872336272722,0.0]
```

Use `BIND_ADDR` to set the listen address or call `pyloudnorm_peak_normalize::peak_normalize` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port pyloudnorm-peak-normalize` to check this endpoint against Python.

[pyloudnorm 0.2.0](https://pypi.org/project/pyloudnorm/0.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

音声のピークを正規化。Python原版の `pyloudnorm.normalize.peak` に対応します。無音以外のモノラル信号に、dBFSで指定した目標ピークを適用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pyloudnorm-peak-normalize
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"samples":[0.25,-0.5,0],"target_db":-6}' \
  http://127.0.0.1:8351/peak-normalize
```

応答例

```json
[0.2505936168136361,-0.5011872336272722,0.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pyloudnorm_peak_normalize::peak_normalize` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port pyloudnorm-peak-normalize` を付けると単体で検証できます。

[pyloudnorm 0.2.0](https://pypi.org/project/pyloudnorm/0.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# wordfreq-zipf-frequency

[English](#english) · [日本語](#日本語)

## English

Convert word-frequency scales. The reference is `wordfreq.zipf_to_freq / freq_to_zipf`. Converts between proportions and logarithmic Zipf values for one or more frequencies.

From the workspace root

```sh
cargo run --locked -p wordfreq-zipf-frequency
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"direction":"frequency","values":[0,3,6,9]}' \
  http://127.0.0.1:8394/zipf-frequency
```

Example response

```json
[1e-09,1e-06,0.001,1.0]
```

Use `BIND_ADDR` to set the listen address or call `wordfreq_zipf_frequency::zipf_frequency` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port wordfreq-zipf-frequency` to check this endpoint against Python.

[wordfreq 3.1.1](https://pypi.org/project/wordfreq/3.1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

単語頻度の尺度を変換。Python原版の `wordfreq.zipf_to_freq / freq_to_zipf` に対応します。出現割合と対数Zipf値を複数の数値について相互変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p wordfreq-zipf-frequency
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"direction":"frequency","values":[0,3,6,9]}' \
  http://127.0.0.1:8394/zipf-frequency
```

応答例

```json
[1e-09,1e-06,0.001,1.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `wordfreq_zipf_frequency::zipf_frequency` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port wordfreq-zipf-frequency` を付けると単体で検証できます。

[wordfreq 3.1.1](https://pypi.org/project/wordfreq/3.1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# keras-pad-sequences

[English](#english) · [日本語](#日本語)

## English

Pad and truncate variable-length integer sequences. The reference is `keras.utils.pad_sequences`. Uses signed integer sequences, an explicit positive maximum length and independent pre/post padding and truncation. Limits output to one million entries.

From the workspace root

```sh
cargo run --locked -p keras-pad-sequences
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"sequences":[[1,2,3],[9],[]],"maxlen":2,"padding":"pre","truncating":"post","value":0}' \
  http://127.0.0.1:8223/pad-sequences
```

Example response

```json
[[1,2],[0,9],[0,0]]
```

Use `BIND_ADDR` to set the listen address or call `keras_pad_sequences::pad_sequences` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port keras-pad-sequences` to check this endpoint against Python.

[keras 3.15.1](https://pypi.org/project/keras/3.15.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

長さの異なる整数系列をパディング・切り詰めする。Python原版の `keras.utils.pad_sequences` に対応します。整数系列と正の最大長を指定し、パディングと切り詰めの方向を個別に設定できます。出力は100万要素までです。

ワークスペースのルートで起動

```sh
cargo run --locked -p keras-pad-sequences
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"sequences":[[1,2,3],[9],[]],"maxlen":2,"padding":"pre","truncating":"post","value":0}' \
  http://127.0.0.1:8223/pad-sequences
```

応答例

```json
[[1,2],[0,9],[0,0]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `keras_pad_sequences::pad_sequences` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port keras-pad-sequences` を付けると単体で検証できます。

[keras 3.15.1](https://pypi.org/project/keras/3.15.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

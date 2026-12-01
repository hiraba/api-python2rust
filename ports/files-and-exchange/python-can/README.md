# python-can-fd-lengths

[English](#english) · [日本語](#日本語)

## English

Map CAN FD payload sizes to data length codes. The reference is `can.util.len2dlc / dlc2len`. Returns the smallest DLC and its wire payload capacity for each length from zero through 64 bytes.

From the workspace root

```sh
cargo run --locked -p python-can-fd-lengths
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"lengths":[0,8,9,13,63]}' \
  http://127.0.0.1:8383/fd-lengths
```

Example response

```json
[[0,0],[8,8],[9,12],[10,16],[15,64]]
```

Use `BIND_ADDR` to set the listen address or call `python_can_fd_lengths::fd_lengths` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port python-can-fd-lengths` to check this endpoint against Python.

[python-can 4.6.1](https://pypi.org/project/python-can/4.6.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

CAN FDの長さコードを計算。Python原版の `can.util.len2dlc / dlc2len` に対応します。0〜64バイトの各要求長について、最小のDLCと対応する送信容量を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p python-can-fd-lengths
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"lengths":[0,8,9,13,63]}' \
  http://127.0.0.1:8383/fd-lengths
```

応答例

```json
[[0,0],[8,8],[9,12],[10,16],[15,64]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `python_can_fd_lengths::fd_lengths` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port python-can-fd-lengths` を付けると単体で検証できます。

[python-can 4.6.1](https://pypi.org/project/python-can/4.6.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

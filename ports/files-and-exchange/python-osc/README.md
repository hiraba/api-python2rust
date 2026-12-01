# python-osc-int-message

[English](#english) · [日本語](#日本語)

## English

Encode integer OSC messages. The reference is `pythonosc.osc_message_builder.OscMessageBuilder`. Writes an OSC address, an int32 type-tag string and big-endian arguments with four-byte string alignment.

From the workspace root

```sh
cargo run --locked -p python-osc-int-message
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"address":"/tea/count","values":[2,-3]}' \
  http://127.0.0.1:8380/int-message
```

Example response

```json
[47,116,101,97,47,99,111,117,110,116,0,0,44,105,105,0,0,0,0,2,255,255,255,253]
```

Use `BIND_ADDR` to set the listen address or call `python_osc_int_message::int_message` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port python-osc-int-message` to check this endpoint against Python.

[python-osc 1.10.3](https://pypi.org/project/python-osc/1.10.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

整数のOSCメッセージを符号化。Python原版の `pythonosc.osc_message_builder.OscMessageBuilder` に対応します。アドレス、int32の型タグ、ビッグエンディアンの引数を書き出し、文字列を4バイト境界に揃えます。

ワークスペースのルートで起動

```sh
cargo run --locked -p python-osc-int-message
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"address":"/tea/count","values":[2,-3]}' \
  http://127.0.0.1:8380/int-message
```

応答例

```json
[47,116,101,97,47,99,111,117,110,116,0,0,44,105,105,0,0,0,0,2,255,255,255,253]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `python_osc_int_message::int_message` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port python-osc-int-message` を付けると単体で検証できます。

[python-osc 1.10.3](https://pypi.org/project/python-osc/1.10.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

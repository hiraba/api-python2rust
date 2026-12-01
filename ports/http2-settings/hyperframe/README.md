# hyperframe-settings

[English](#english) · [日本語](#日本語)

## English

Serialize HTTP/2 SETTINGS frames. The reference is `hyperframe.frame.SettingsFrame.serialize`. Encodes ordered unique 8-bit setting IDs and unsigned 32-bit values on stream zero. ACK frames must be empty.

From the workspace root

```sh
cargo run --locked -p hyperframe-settings
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"settings":[[1,4096],[3,100]],"ack":false}' \
  http://127.0.0.1:8186/settings-frame
```

Example response

```json
[0,0,12,4,0,0,0,0,0,0,1,0,0,16,0,0,3,0,0,0,100]
```

Use `BIND_ADDR` to set the listen address or call `hyperframe_settings::settings_frame` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port hyperframe-settings` to check this endpoint against Python.

[hyperframe 6.1.0](https://pypi.org/project/hyperframe/6.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

HTTP/2のSETTINGSフレームをシリアライズ。Python原版の `hyperframe.frame.SettingsFrame.serialize` に対応します。ストリーム0の設定IDと値を指定順に符号化します。IDは重複しない8ビット整数、値は32ビット整数で、ACK時の設定は空にします。

ワークスペースのルートで起動

```sh
cargo run --locked -p hyperframe-settings
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"settings":[[1,4096],[3,100]],"ack":false}' \
  http://127.0.0.1:8186/settings-frame
```

応答例

```json
[0,0,12,4,0,0,0,0,0,0,1,0,0,16,0,0,3,0,0,0,100]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `hyperframe_settings::settings_frame` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port hyperframe-settings` を付けると単体で検証できます。

[hyperframe 6.1.0](https://pypi.org/project/hyperframe/6.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

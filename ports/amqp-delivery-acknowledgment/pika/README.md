# pika-basic-ack

[English](#english) · [日本語](#日本語)

## English

Encode AMQP delivery acknowledgments. The reference is `pika.spec.Basic.Ack.encode`. Encodes the Basic.Ack method arguments as an unsigned 64-bit delivery tag and the multiple flag. Returns the nine payload bytes.

From the workspace root

```sh
cargo run --locked -p pika-basic-ack
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"delivery_tag":258,"multiple":true}' \
  http://127.0.0.1:8210/ack-payload
```

Example response

```json
[0,0,0,0,0,0,1,2,1]
```

Use `BIND_ADDR` to set the listen address or call `pika_basic_ack::ack_payload` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port pika-basic-ack` to check this endpoint against Python.

[pika 1.5.0](https://pypi.org/project/pika/1.5.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

AMQPの配送確認データを符号化。Python原版の `pika.spec.Basic.Ack.encode` に対応します。Basic.Ackメソッドの引数となる64ビット配送タグと一括確認フラグを9バイトに符号化します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pika-basic-ack
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"delivery_tag":258,"multiple":true}' \
  http://127.0.0.1:8210/ack-payload
```

応答例

```json
[0,0,0,0,0,0,1,2,1]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pika_basic_ack::ack_payload` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port pika-basic-ack` を付けると単体で検証できます。

[pika 1.5.0](https://pypi.org/project/pika/1.5.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

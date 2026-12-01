# kafka-key-hash

[English](#english) · [日本語](#日本語)

## English

Hash Kafka message keys for partitioning. The reference is `kafka.partitioner.default.murmur2`. Accepts a byte array and returns the unsigned 32-bit Kafka-compatible Murmur2 key hash.

From the workspace root

```sh
cargo run --locked -p kafka-key-hash
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"key":[114,117,115,116]}' \
  http://127.0.0.1:8155/key-hash
```

Example response

```json
2360595534
```

Use `BIND_ADDR` to set the listen address or call `kafka_key_hash::key_hash` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port kafka-key-hash` to check this endpoint against Python.

[kafka-python 3.0.13](https://pypi.org/project/kafka-python/3.0.13/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Kafkaのパーティション選択用にキーをハッシュ。Python原版の `kafka.partitioner.default.murmur2` に対応します。バイト配列からKafka互換の符号なし32ビットMurmur2ハッシュ値を求めます。

ワークスペースのルートで起動

```sh
cargo run --locked -p kafka-key-hash
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"key":[114,117,115,116]}' \
  http://127.0.0.1:8155/key-hash
```

応答例

```json
2360595534
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `kafka_key_hash::key_hash` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port kafka-key-hash` を付けると単体で検証できます。

[kafka-python 3.0.13](https://pypi.org/project/kafka-python/3.0.13/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

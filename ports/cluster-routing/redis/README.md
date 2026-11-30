# redis-keyslot

[English](#english) · [日本語](#日本語)

## English

Route Redis Cluster keys to hash slots. The reference is `redis.crc.key_slot`. Accepts UTF-8 keys, including hash tags in braces. Returns an integer from 0 to 16383.

From the workspace root

```sh
cargo run --locked -p redis-keyslot
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"key":"orders:{tokyo}:42"}' \
  http://127.0.0.1:8056/key-slot
```

Example response

```json
7598
```

Use `BIND_ADDR` to set the listen address or call `redis_keyslot::key_slot` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port redis-keyslot` to check this endpoint against Python.

[redis 8.2.0](https://pypi.org/project/redis/8.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Redis Clusterのキーからスロット番号を取得。Python原版の `redis.crc.key_slot` に対応します。UTF-8のキーと波括弧のハッシュタグに対応し、0～16383の整数を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p redis-keyslot
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"key":"orders:{tokyo}:42"}' \
  http://127.0.0.1:8056/key-slot
```

応答例

```json
7598
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `redis_keyslot::key_slot` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port redis-keyslot` を付けると単体で検証できます。

[redis 8.2.0](https://pypi.org/project/redis/8.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# pymongo-objectid

[English](#english) · [日本語](#日本語)

## English

Decode a MongoDB ObjectId. The reference is `bson.ObjectId.generation_time and binary`. Decodes all 12 bytes of a hexadecimal ObjectId and returns its unsigned creation timestamp in Unix seconds.

From the workspace root

```sh
cargo run --locked -p pymongo-objectid
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"hex":"507f1f77bcf86cd799439011"}' \
  http://127.0.0.1:8154/decode-id
```

Example response

```json
[1350508407,[80,127,31,119,188,248,108,215,153,67,144,17]]
```

Use `BIND_ADDR` to set the listen address or call `pymongo_objectid::decode_id` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port pymongo-objectid` to check this endpoint against Python.

[pymongo 4.20.2](https://pypi.org/project/pymongo/4.20.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

MongoDBのObjectIdをデコード。Python原版の `bson.ObjectId.generation_time and binary` に対応します。24桁の16進ObjectIdを12バイトに復元し、作成時刻をUnix秒で返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pymongo-objectid
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"hex":"507f1f77bcf86cd799439011"}' \
  http://127.0.0.1:8154/decode-id
```

応答例

```json
[1350508407,[80,127,31,119,188,248,108,215,153,67,144,17]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pymongo_objectid::decode_id` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port pymongo-objectid` を付けると単体で検証できます。

[pymongo 4.20.2](https://pypi.org/project/pymongo/4.20.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

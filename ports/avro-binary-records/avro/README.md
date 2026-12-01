# avro-record

[English](#english) · [日本語](#日本語)

## English

Encode a typed Avro binary record. The reference is `avro.io.DatumWriter.write`. Uses an ordered record schema with an id (long), name (string) and scores (array of int). Returns raw Avro datum bytes.

From the workspace root

```sh
cargo run --locked -p avro-record
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"id":-3,"name":"Ada","scores":[10,-1]}' \
  http://127.0.0.1:8212/encode-record
```

Example response

```json
[5,6,65,100,97,4,20,1,0]
```

Use `BIND_ADDR` to set the listen address or call `avro_record::encode_record` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port avro-record` to check this endpoint against Python.

[avro 1.12.2](https://pypi.org/project/avro/1.12.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

型付きAvroレコードをバイナリに符号化。Python原版の `avro.io.DatumWriter.write` に対応します。id（long）・name（string）・scores（intの配列）の順で定義したスキーマに従って、Avroデータ本体のバイト列を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p avro-record
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"id":-3,"name":"Ada","scores":[10,-1]}' \
  http://127.0.0.1:8212/encode-record
```

応答例

```json
[5,6,65,100,97,4,20,1,0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `avro_record::encode_record` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port avro-record` を付けると単体で検証できます。

[avro 1.12.2](https://pypi.org/project/avro/1.12.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

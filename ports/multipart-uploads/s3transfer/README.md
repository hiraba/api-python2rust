# s3transfer-chunks

[English](#english) · [日本語](#日本語)

## English

Size multipart upload chunks. The reference is `s3transfer.utils.ChunksizeAdjuster.adjust_chunksize`. Uses default part-count and size limits with a positive proposed chunk size and optional total length in bytes.

From the workspace root

```sh
cargo run --locked -p s3transfer-chunks
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"current":8388608,"size":100000000000}' \
  http://127.0.0.1:8156/chunk-size
```

Example response

```json
16777216
```

Use `BIND_ADDR` to set the listen address or call `s3transfer_chunks::chunk_size` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port s3transfer-chunks` to check this endpoint against Python.

[s3transfer 0.19.3](https://pypi.org/project/s3transfer/0.19.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

マルチパートアップロードのチャンクサイズを決める。Python原版の `s3transfer.utils.ChunksizeAdjuster.adjust_chunksize` に対応します。候補サイズと任意のファイル長をバイト単位で受け取り、原版の標準パート数・サイズ制限を適用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p s3transfer-chunks
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"current":8388608,"size":100000000000}' \
  http://127.0.0.1:8156/chunk-size
```

応答例

```json
16777216
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `s3transfer_chunks::chunk_size` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port s3transfer-chunks` を付けると単体で検証できます。

[s3transfer 0.19.3](https://pypi.org/project/s3transfer/0.19.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

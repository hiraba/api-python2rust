# dulwich-blob-id

[English](#english) · [日本語](#日本語)

## English

Compute the Git identifier of a blob. The reference is `dulwich.objects.Blob.from_string and Blob.id`. Computes the classic SHA-1 Git object ID for arbitrary bytes, including the blob header and exact byte length.

From the workspace root

```sh
cargo run --locked -p dulwich-blob-id
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[104,101,108,108,111,10]}' \
  http://127.0.0.1:8233/blob-id
```

Example response

```json
"ce013625030ba8dba906f756967f9e9ca394464a"
```

Use `BIND_ADDR` to set the listen address or call `dulwich_blob_id::blob_id` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port dulwich-blob-id` to check this endpoint against Python.

[dulwich 1.2.22](https://pypi.org/project/dulwich/1.2.22/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Git blobのオブジェクトIDを計算。Python原版の `dulwich.objects.Blob.from_string and Blob.id` に対応します。blobヘッダーとバイト長を含め、任意のバイト列から従来のSHA-1形式のGitオブジェクトIDを求めます。

ワークスペースのルートで起動

```sh
cargo run --locked -p dulwich-blob-id
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[104,101,108,108,111,10]}' \
  http://127.0.0.1:8233/blob-id
```

応答例

```json
"ce013625030ba8dba906f756967f9e9ca394464a"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `dulwich_blob_id::blob_id` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port dulwich-blob-id` を付けると単体で検証できます。

[dulwich 1.2.22](https://pypi.org/project/dulwich/1.2.22/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

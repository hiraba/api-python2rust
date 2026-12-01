# zarr-chunk-keys

[English](#english) · [日本語](#日本語)

## English

Encode Zarr array chunk keys. The reference is `zarr.core.chunk_key_encodings.DefaultChunkKeyEncoding and V2ChunkKeyEncoding`. Supports default and v2 encodings with dot or slash separators, including scalar arrays and nonnegative integer chunk coordinates.

From the workspace root

```sh
cargo run --locked -p zarr-chunk-keys
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"encoding":"default","separator":"/","coords":[1,0,12]}' \
  http://127.0.0.1:8200/chunk-key
```

Example response

```json
"c/1/0/12"
```

Use `BIND_ADDR` to set the listen address or call `zarr_chunk_keys::chunk_key` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port zarr-chunk-keys` to check this endpoint against Python.

[zarr 3.4.2](https://pypi.org/project/zarr/3.4.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Zarr配列のチャンクキーを符号化。Python原版の `zarr.core.chunk_key_encodings.DefaultChunkKeyEncoding and V2ChunkKeyEncoding` に対応します。default・v2形式とドット・スラッシュ区切りに対応し、スカラー配列または非負整数のチャンク座標をキーにします。

ワークスペースのルートで起動

```sh
cargo run --locked -p zarr-chunk-keys
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"encoding":"default","separator":"/","coords":[1,0,12]}' \
  http://127.0.0.1:8200/chunk-key
```

応答例

```json
"c/1/0/12"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `zarr_chunk_keys::chunk_key` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port zarr-chunk-keys` を付けると単体で検証できます。

[zarr 3.4.2](https://pypi.org/project/zarr/3.4.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

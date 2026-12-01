# filetype-image-signature

[English](#english) · [日本語](#日本語)

## English

Detect JPEG, PNG and GIF signatures. The reference is `filetype.types.image.Jpeg / Png / Gif`. Matches these three filetype detectors in header bytes and returns a MIME type or null.

From the workspace root

```sh
cargo run --locked -p filetype-image-signature
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[137,80,78,71,13,10]}' \
  http://127.0.0.1:8320/image-signature
```

Example response

```json
"image/png"
```

Use `BIND_ADDR` to set the listen address or call `filetype_image_signature::image_signature` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port filetype-image-signature` to check this endpoint against Python.

[filetype 1.2.0](https://pypi.org/project/filetype/1.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

画像シグネチャからMIMEタイプを判定。Python原版の `filetype.types.image.Jpeg / Png / Gif` に対応します。JPEG、PNG、GIFの先頭バイトを照合し、該当しない場合はnullを返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p filetype-image-signature
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[137,80,78,71,13,10]}' \
  http://127.0.0.1:8320/image-signature
```

応答例

```json
"image/png"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `filetype_image_signature::image_signature` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port filetype-image-signature` を付けると単体で検証できます。

[filetype 1.2.0](https://pypi.org/project/filetype/1.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# imagesize-header-dimensions

[English](#english) · [日本語](#日本語)

## English

Read dimensions from PNG and GIF headers. The reference is `imagesize.get`. Reads PNG IHDR or GIF87a/GIF89a dimensions from header bytes.

From the workspace root

```sh
cargo run --locked -p imagesize-header-dimensions
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[71,73,70,56,57,97,20,0,30,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}' \
  http://127.0.0.1:8262/header-dimensions
```

Example response

```json
[20,30]
```

Use `BIND_ADDR` to set the listen address or call `imagesize_header_dimensions::header_dimensions` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port imagesize-header-dimensions` to check this endpoint against Python.

[imagesize 2.0.1](https://pypi.org/project/imagesize/2.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

PNG・GIFヘッダーから寸法を取得。Python原版の `imagesize.get` に対応します。PNGのIHDRおよびGIF87a・GIF89aのヘッダーから幅と高さを読み取ります。

ワークスペースのルートで起動

```sh
cargo run --locked -p imagesize-header-dimensions
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[71,73,70,56,57,97,20,0,30,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}' \
  http://127.0.0.1:8262/header-dimensions
```

応答例

```json
[20,30]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `imagesize_header_dimensions::header_dimensions` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port imagesize-header-dimensions` を付けると単体で検証できます。

[imagesize 2.0.1](https://pypi.org/project/imagesize/2.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

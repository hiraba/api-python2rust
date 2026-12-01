# rasterio-bounds-window

[English](#english) · [日本語](#日本語)

## English

Map geographic bounds to a raster window. The reference is `rasterio.windows.from_bounds`. Uses a north-up affine transform with positive pixel widths and heights. Returns column offset, row offset, width and height in pixels.

From the workspace root

```sh
cargo run --locked -p rasterio-bounds-window
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"origin":[100,200],"pixel":[10,5],"bounds":[110,180,150,195]}' \
  http://127.0.0.1:8287/bounds-window
```

Example response

```json
[1.0,1.0,4.0,3.0]
```

Use `BIND_ADDR` to set the listen address or call `rasterio_bounds_window::bounds_window` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port rasterio-bounds-window` to check this endpoint against Python.

[rasterio 1.5.2](https://pypi.org/project/rasterio/1.5.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

地理的範囲をラスタの読取窓に変換。Python原版の `rasterio.windows.from_bounds` に対応します。北向きのアフィン変換と正の画素寸法を使い、列・行オフセット、幅、高さを画素単位で返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p rasterio-bounds-window
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"origin":[100,200],"pixel":[10,5],"bounds":[110,180,150,195]}' \
  http://127.0.0.1:8287/bounds-window
```

応答例

```json
[1.0,1.0,4.0,3.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `rasterio_bounds_window::bounds_window` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port rasterio-bounds-window` を付けると単体で検証できます。

[rasterio 1.5.2](https://pypi.org/project/rasterio/1.5.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

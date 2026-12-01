# pydicom-rescale

[English](#english) · [日本語](#日本語)

## English

Apply a DICOM modality rescale. The reference is `pydicom.pixels.apply_rescale`. Applies RescaleSlope and RescaleIntercept to integer pixel samples and returns floating-point intensities. This endpoint accepts explicit coefficients.

From the workspace root

```sh
cargo run --locked -p pydicom-rescale
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pixels":[0,512,1024],"slope":1,"intercept":-1024}' \
  http://127.0.0.1:8199/rescale-pixels
```

Example response

```json
[-1024.0,-512.0,0.0]
```

Use `BIND_ADDR` to set the listen address or call `pydicom_rescale::rescale_pixels` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port pydicom-rescale` to check this endpoint against Python.

[pydicom 3.0.2](https://pypi.org/project/pydicom/3.0.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

DICOMのモダリティ変換を画素値に適用。Python原版の `pydicom.pixels.apply_rescale` に対応します。整数画素に指定のRescaleSlopeとRescaleInterceptを適用し、浮動小数点の強度値を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pydicom-rescale
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pixels":[0,512,1024],"slope":1,"intercept":-1024}' \
  http://127.0.0.1:8199/rescale-pixels
```

応答例

```json
[-1024.0,-512.0,0.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pydicom_rescale::rescale_pixels` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port pydicom-rescale` を付けると単体で検証できます。

[pydicom 3.0.2](https://pypi.org/project/pydicom/3.0.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

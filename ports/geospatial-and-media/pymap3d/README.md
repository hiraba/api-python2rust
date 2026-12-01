# pymap3d-ecef-position

[English](#english) · [日本語](#日本語)

## English

Convert geodetic coordinates to Earth-centered coordinates. The reference is `pymap3d.geodetic2ecef`. Uses the WGS84 ellipsoid, degrees and ellipsoidal height in metres. Returns X, Y and Z in metres.

From the workspace root

```sh
cargo run --locked -p pymap3d-ecef-position
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"latitude":0,"longitude":0,"height":120}' \
  http://127.0.0.1:8353/ecef-position
```

Example response

```json
[6378257.0,0.0,0.0]
```

Use `BIND_ADDR` to set the listen address or call `pymap3d_ecef_position::ecef_position` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port pymap3d-ecef-position` to check this endpoint against Python.

[pymap3d 3.2.0](https://pypi.org/project/pymap3d/3.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

測地座標を地球中心直交座標へ変換。Python原版の `pymap3d.geodetic2ecef` に対応します。WGS84楕円体上の緯度・経度・楕円体高から、メートル単位のX、Y、Zを算出します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pymap3d-ecef-position
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"latitude":0,"longitude":0,"height":120}' \
  http://127.0.0.1:8353/ecef-position
```

応答例

```json
[6378257.0,0.0,0.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pymap3d_ecef_position::ecef_position` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port pymap3d-ecef-position` を付けると単体で検証できます。

[pymap3d 3.2.0](https://pypi.org/project/pymap3d/3.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

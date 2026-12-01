# astropy-spherical

[English](#english) · [日本語](#日本語)

## English

Convert Cartesian coordinates to spherical coordinates. The reference is `astropy.coordinates.cartesian_to_spherical`. Returns radius, latitude and longitude in that order. Angles are in radians and longitude uses the interval [0, 2π). The squared radius must fit in a finite 64-bit float.

From the workspace root

```sh
cargo run --locked -p astropy-spherical
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"x":1,"y":0,"z":0}' \
  http://127.0.0.1:8168/spherical
```

Example response

```json
[1.0,0.0,0.0]
```

Use `BIND_ADDR` to set the listen address or call `astropy_spherical::spherical` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port astropy-spherical` to check this endpoint against Python.

[astropy 8.0.3](https://pypi.org/project/astropy/8.0.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

直交座標を球面座標に変換。Python原版の `astropy.coordinates.cartesian_to_spherical` に対応します。半径・緯度・経度の順に返します。角度の単位はラジアンで、経度は0以上2π未満です。半径の二乗は64ビット浮動小数点で表現できる範囲に限ります。

ワークスペースのルートで起動

```sh
cargo run --locked -p astropy-spherical
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"x":1,"y":0,"z":0}' \
  http://127.0.0.1:8168/spherical
```

応答例

```json
[1.0,0.0,0.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `astropy_spherical::spherical` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port astropy-spherical` を付けると単体で検証できます。

[astropy 8.0.3](https://pypi.org/project/astropy/8.0.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# geographiclib-spherical-distance

[English](#english) · [日本語](#日本語)

## English

Compute spherical geodesic distance. The reference is `geographiclib.geodesic.Geodesic.Inverse`. Solves the inverse problem on a sphere with a positive radius and coordinates in degrees. Returns distance in the radius unit.

From the workspace root

```sh
cargo run --locked -p geographiclib-spherical-distance
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"first":[0,0],"second":[0,90],"radius":1}' \
  http://127.0.0.1:8285/spherical-distance
```

Example response

```json
1.5707963267948966
```

Use `BIND_ADDR` to set the listen address or call `geographiclib_spherical_distance::spherical_distance` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port geographiclib-spherical-distance` to check this endpoint against Python.

[geographiclib 2.1](https://pypi.org/project/geographiclib/2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

球面上の測地距離を計算。Python原版の `geographiclib.geodesic.Geodesic.Inverse` に対応します。正の球半径と度単位の緯度経度を受け取り、半径と同じ単位で距離を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p geographiclib-spherical-distance
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"first":[0,0],"second":[0,90],"radius":1}' \
  http://127.0.0.1:8285/spherical-distance
```

応答例

```json
1.5707963267948966
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `geographiclib_spherical_distance::spherical_distance` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port geographiclib-spherical-distance` を付けると単体で検証できます。

[geographiclib 2.1](https://pypi.org/project/geographiclib/2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

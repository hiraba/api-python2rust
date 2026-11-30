# shapely-interpolate

[English](#english) · [日本語](#日本語)

## English

Locate a point along a 2D polyline. The reference is `shapely.line_interpolate_point`. Use a finite planar LineString of at least two vertices. Negative distances are measured from the end. Normalized distances are fractions of the total length.

From the workspace root

```sh
cargo run --locked -p shapely-interpolate
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"vertices":[[0,0],[3,0],[3,4]],"distance":-2,"normalized":false}' \
  http://127.0.0.1:8099/interpolate
```

Example response

```json
[3.0,2.0]
```

Use `BIND_ADDR` to set the listen address or call `shapely_interpolate::interpolate` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port shapely-interpolate` to check this endpoint against Python.

[shapely 2.2.0](https://pypi.org/project/shapely/2.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

2次元折れ線上の指定距離にある点を取得。Python原版の `shapely.line_interpolate_point` に対応します。2点以上の平面折れ線を指定します。負の距離は終点基準です。normalizedでは全長に対する比率を指定します。

ワークスペースのルートで起動

```sh
cargo run --locked -p shapely-interpolate
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"vertices":[[0,0],[3,0],[3,4]],"distance":-2,"normalized":false}' \
  http://127.0.0.1:8099/interpolate
```

応答例

```json
[3.0,2.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `shapely_interpolate::interpolate` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port shapely-interpolate` を付けると単体で検証できます。

[shapely 2.2.0](https://pypi.org/project/shapely/2.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

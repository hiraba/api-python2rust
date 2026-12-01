# svgpathtools-cubic

[English](#english) · [日本語](#日本語)

## English

Sample points on a cubic Bézier curve. The reference is `svgpathtools.CubicBezier.point`. Uses four SVG control points and arbitrary sample parameters in [0, 1], preserving sample order.

From the workspace root

```sh
cargo run --locked -p svgpathtools-cubic
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"control":[[0,0],[0,2],[2,2],[2,0]],"parameters":[0,0.5,1]}' \
  http://127.0.0.1:8202/sample-curve
```

Example response

```json
[[0.0,0.0],[1.0,1.5],[2.0,0.0]]
```

Use `BIND_ADDR` to set the listen address or call `svgpathtools_cubic::sample_curve` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port svgpathtools-cubic` to check this endpoint against Python.

[svgpathtools 1.8.0](https://pypi.org/project/svgpathtools/1.8.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

3次ベジェ曲線上の座標を求める。Python原版の `svgpathtools.CubicBezier.point` に対応します。SVG形式の4制御点と0〜1のパラメーターを受け取り、指定された順序で曲線上の座標を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p svgpathtools-cubic
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"control":[[0,0],[0,2],[2,2],[2,0]],"parameters":[0,0.5,1]}' \
  http://127.0.0.1:8202/sample-curve
```

応答例

```json
[[0.0,0.0],[1.0,1.5],[2.0,0.0]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `svgpathtools_cubic::sample_curve` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port svgpathtools-cubic` を付けると単体で検証できます。

[svgpathtools 1.8.0](https://pypi.org/project/svgpathtools/1.8.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

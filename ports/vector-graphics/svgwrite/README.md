# svgwrite-polyline

[English](#english) · [日本語](#日本語)

## English

Serialize an SVG polyline element. The reference is `svgwrite.shapes.Polyline.tostring`. Serializes ordered integer coordinate pairs into a standalone polyline element.

From the workspace root

```sh
cargo run --locked -p svgwrite-polyline
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"points":[[0,0],[10,-2],[4,4]]}' \
  http://127.0.0.1:8290/polyline
```

Example response

```json
"<polyline points=\"0,0 10,-2 4,4\" />"
```

Use `BIND_ADDR` to set the listen address or call `svgwrite_polyline::polyline` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port svgwrite-polyline` to check this endpoint against Python.

[svgwrite 1.4.3](https://pypi.org/project/svgwrite/1.4.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

SVGのポリライン要素を生成。Python原版の `svgwrite.shapes.Polyline.tostring` に対応します。整数の座標対から折れ線のSVG要素を生成します。

ワークスペースのルートで起動

```sh
cargo run --locked -p svgwrite-polyline
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"points":[[0,0],[10,-2],[4,4]]}' \
  http://127.0.0.1:8290/polyline
```

応答例

```json
"<polyline points=\"0,0 10,-2 4,4\" />"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `svgwrite_polyline::polyline` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port svgwrite-polyline` を付けると単体で検証できます。

[svgwrite 1.4.3](https://pypi.org/project/svgwrite/1.4.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

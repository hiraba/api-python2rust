# plotly-colorscale

[English](#english) · [日本語](#日本語)

## English

Sample an RGB color scale. The reference is `plotly.colors.sample_colorscale`. Specify ordered stops spanning 0 to 1 with RGB channels from 0 to 255. Returns normalized floating-point triples at the requested positions.

From the workspace root

```sh
cargo run --locked -p plotly-colorscale
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"stops":[[0,[0,0,0]],[1,[255,128,0]]],"points":[0,0.5,1]}' \
  http://127.0.0.1:8095/sample
```

Example response

```json
[[0.0,0.0,0.0],[0.5,0.25098039215686274,0.0],[1.0,0.5019607843137255,0.0]]
```

Use `BIND_ADDR` to set the listen address or call `plotly_colorscale::sample` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port plotly-colorscale` to check this endpoint against Python.

[plotly 7.2.0](https://pypi.org/project/plotly/7.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

RGBカラースケールを補間。Python原版の `plotly.colors.sample_colorscale` に対応します。0～1を覆う昇順のストップと0～255のRGB値を指定します。各位置で補間した正規化RGB値を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p plotly-colorscale
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"stops":[[0,[0,0,0]],[1,[255,128,0]]],"points":[0,0.5,1]}' \
  http://127.0.0.1:8095/sample
```

応答例

```json
[[0.0,0.0,0.0],[0.5,0.25098039215686274,0.0],[1.0,0.5019607843137255,0.0]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `plotly_colorscale::sample` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port plotly-colorscale` を付けると単体で検証できます。

[plotly 7.2.0](https://pypi.org/project/plotly/7.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

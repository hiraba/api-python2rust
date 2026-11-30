# bokeh-linear-palette

[English](#english) · [日本語](#日本語)

## English

Select evenly spaced colors from a palette. The reference is `bokeh.palettes.linear_palette`. Uses the reference linspace/floor rule. The requested count ranges from zero through the input length.

From the workspace root

```sh
cargo run --locked -p bokeh-linear-palette
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"palette":["navy","blue","cyan","white"],"count":3}' \
  http://127.0.0.1:8096/linear-palette
```

Example response

```json
["navy","blue","white"]
```

Use `BIND_ADDR` to set the listen address or call `bokeh_linear_palette::linear_palette` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port bokeh-linear-palette` to check this endpoint against Python.

[bokeh 3.10.2](https://pypi.org/project/bokeh/3.10.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

パレットから等間隔に色を選択。Python原版の `bokeh.palettes.linear_palette` に対応します。原版と同じlinspaceと切り捨ての規則を使います。色数は0からパレットの長さまで指定できます。

ワークスペースのルートで起動

```sh
cargo run --locked -p bokeh-linear-palette
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"palette":["navy","blue","cyan","white"],"count":3}' \
  http://127.0.0.1:8096/linear-palette
```

応答例

```json
["navy","blue","white"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `bokeh_linear_palette::linear_palette` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port bokeh-linear-palette` を付けると単体で検証できます。

[bokeh 3.10.2](https://pypi.org/project/bokeh/3.10.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

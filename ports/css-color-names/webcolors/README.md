# webcolors-css3

[English](#english) · [日本語](#日本語)

## English

Look up named CSS3 colors. The reference is `webcolors.name_to_hex and hex_to_rgb`. Looks up all CSS3 color names case-insensitively and returns red, green and blue channels.

From the workspace root

```sh
cargo run --locked -p webcolors-css3
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"SteelBlue"}' \
  http://127.0.0.1:8162/named-rgb
```

Example response

```json
[70,130,180]
```

Use `BIND_ADDR` to set the listen address or call `webcolors_css3::named_rgb` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port webcolors-css3` to check this endpoint against Python.

[webcolors 25.10.0](https://pypi.org/project/webcolors/25.10.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

CSS3の色名をRGB値に変換。Python原版の `webcolors.name_to_hex and hex_to_rgb` に対応します。CSS3の全色名を大文字小文字を区別せず検索し、赤・緑・青の各値を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p webcolors-css3
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"SteelBlue"}' \
  http://127.0.0.1:8162/named-rgb
```

応答例

```json
[70,130,180]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `webcolors_css3::named_rgb` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port webcolors-css3` を付けると単体で検証できます。

[webcolors 25.10.0](https://pypi.org/project/webcolors/25.10.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

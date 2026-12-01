# cssutils-color-channels

[English](#english) · [日本語](#日本語)

## English

Read CSS color channels. The reference is `cssutils.css.ColorValue`. Supports hexadecimal RGB, integer rgb(), decimal-alpha rgba() and transparent. Returns red, green, blue and opacity.

From the workspace root

```sh
cargo run --locked -p cssutils-color-channels
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"color":"rgba(21, 42, 84, 0.5)"}' \
  http://127.0.0.1:8371/color-channels
```

Example response

```json
[21.0,42.0,84.0,0.5]
```

Use `BIND_ADDR` to set the listen address or call `cssutils_color_channels::color_channels` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port cssutils-color-channels` to check this endpoint against Python.

[cssutils 2.15.0](https://pypi.org/project/cssutils/2.15.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

CSS色のチャンネルを取得。Python原版の `cssutils.css.ColorValue` に対応します。16進RGB・整数rgb()・小数のアルファを持つrgba()・transparentに対応し、赤緑青と不透明度を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p cssutils-color-channels
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"color":"rgba(21, 42, 84, 0.5)"}' \
  http://127.0.0.1:8371/color-channels
```

応答例

```json
[21.0,42.0,84.0,0.5]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `cssutils_color_channels::color_channels` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port cssutils-color-channels` を付けると単体で検証できます。

[cssutils 2.15.0](https://pypi.org/project/cssutils/2.15.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

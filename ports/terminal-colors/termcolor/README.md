# termcolor-rgb

[English](#english) · [日本語](#日本語)

## English

Format terminal text with RGB colors. The reference is `termcolor.colored`. Formats foreground and background RGB triples with force_color enabled and the terminal reset sequence.

From the workspace root

```sh
cargo run --locked -p termcolor-rgb
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"Rust","foreground":[10,20,200],"background":[255,255,255]}' \
  http://127.0.0.1:8150/color-text
```

Example response

```json
"\u001b[48;2;255;255;255m\u001b[38;2;10;20;200mRust\u001b[0m"
```

Use `BIND_ADDR` to set the listen address or call `termcolor_rgb::color_text` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port termcolor-rgb` to check this endpoint against Python.

[termcolor 3.3.0](https://pypi.org/project/termcolor/3.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

RGB色を付けた端末文字列を生成。Python原版の `termcolor.colored` に対応します。前景色・背景色のRGB値から、強制カラー出力時のANSIシーケンスとリセットを生成します。

ワークスペースのルートで起動

```sh
cargo run --locked -p termcolor-rgb
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"Rust","foreground":[10,20,200],"background":[255,255,255]}' \
  http://127.0.0.1:8150/color-text
```

応答例

```json
"\u001b[48;2;255;255;255m\u001b[38;2;10;20;200mRust\u001b[0m"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `termcolor_rgb::color_text` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port termcolor-rgb` を付けると単体で検証できます。

[termcolor 3.3.0](https://pypi.org/project/termcolor/3.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

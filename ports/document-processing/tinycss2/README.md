# tinycss2-hex-color

[English](#english) · [日本語](#日本語)

## English

Parse CSS3 hexadecimal colors. The reference is `tinycss2.color3.parse_color`. Returns normalized RGBA channels for three- or six-digit hex colors and the transparent keyword.

From the workspace root

```sh
cargo run --locked -p tinycss2-hex-color
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"color":"#aBc"}' \
  http://127.0.0.1:8327/hex-color
```

Example response

```json
[0.6666666666666666,0.7333333333333333,0.8,1.0]
```

Use `BIND_ADDR` to set the listen address or call `tinycss2_hex_color::hex_color` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port tinycss2-hex-color` to check this endpoint against Python.

[tinycss2 1.5.1](https://pypi.org/project/tinycss2/1.5.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

CSS3の16進カラーを解析。Python原版の `tinycss2.color3.parse_color` に対応します。3桁・6桁の色とtransparentを0〜1のRGBAに変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p tinycss2-hex-color
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"color":"#aBc"}' \
  http://127.0.0.1:8327/hex-color
```

応答例

```json
[0.6666666666666666,0.7333333333333333,0.8,1.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `tinycss2_hex_color::hex_color` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port tinycss2-hex-color` を付けると単体で検証できます。

[tinycss2 1.5.1](https://pypi.org/project/tinycss2/1.5.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

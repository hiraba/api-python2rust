# wcwidth-codepoints

[English](#english) · [日本語](#日本語)

## English

Measure terminal cell widths per Unicode scalar. The reference is `wcwidth.wcwidth`. Measures individual code points using the pinned release’s default width table, including control values of −1. The result has one value per scalar.

From the workspace root

```sh
cargo run --locked -p wcwidth-codepoints
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"a界🙂"}' \
  http://127.0.0.1:8161/cell-widths
```

Example response

```json
[1,2,2]
```

Use `BIND_ADDR` to set the listen address or call `wcwidth_codepoints::cell_widths` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port wcwidth-codepoints` to check this endpoint against Python.

[wcwidth 0.9.5](https://pypi.org/project/wcwidth/0.9.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Unicode文字ごとの端末表示幅を求める。Python原版の `wcwidth.wcwidth` に対応します。固定版の標準幅テーブルを使用し、Unicodeスカラーごとに表示幅を返します。制御文字の幅には−1を含みます。

ワークスペースのルートで起動

```sh
cargo run --locked -p wcwidth-codepoints
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"a界🙂"}' \
  http://127.0.0.1:8161/cell-widths
```

応答例

```json
[1,2,2]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `wcwidth_codepoints::cell_widths` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port wcwidth-codepoints` を付けると単体で検証できます。

[wcwidth 0.9.5](https://pypi.org/project/wcwidth/0.9.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

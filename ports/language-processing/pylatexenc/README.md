# pylatexenc-greek-symbols

[English](#english) · [日本語](#日本語)

## English

Convert Greek letter macros to Unicode. The reference is `pylatexenc.latex2text.LatexNodes2Text`. Accepts individual Greek letter macro names without the backslash, including the common variant forms.

From the workspace root

```sh
cargo run --locked -p pylatexenc-greek-symbols
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"names":["alpha","varepsilon","Omega"]}' \
  http://127.0.0.1:8400/greek-symbols
```

Example response

```json
["α","ε","Ω"]
```

Use `BIND_ADDR` to set the listen address or call `pylatexenc_greek_symbols::greek_symbols` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port pylatexenc-greek-symbols` to check this endpoint against Python.

[pylatexenc 2.11](https://pypi.org/project/pylatexenc/2.11/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

LaTeXのギリシャ文字マクロをUnicodeに変換。Python原版の `pylatexenc.latex2text.LatexNodes2Text` に対応します。バックスラッシュなしのマクロ名を受け取り、一般的な字形変種にも対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pylatexenc-greek-symbols
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"names":["alpha","varepsilon","Omega"]}' \
  http://127.0.0.1:8400/greek-symbols
```

応答例

```json
["α","ε","Ω"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pylatexenc_greek_symbols::greek_symbols` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port pylatexenc-greek-symbols` を付けると単体で検証できます。

[pylatexenc 2.11](https://pypi.org/project/pylatexenc/2.11/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# ftfy-typography

[English](#english) · [日本語](#日本語)

## English

Normalize curly quotes and line breaks. The reference is `ftfy.fixes.uncurl_quotes and fix_line_breaks`. Applies uncurl_quotes followed by fix_line_breaks to Unicode text.

From the workspace root

```sh
cargo run --locked -p ftfy-typography
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"“hello”\r\nworld"}' \
  http://127.0.0.1:8158/normalize-text
```

Example response

```json
"\"hello\"\nworld"
```

Use `BIND_ADDR` to set the listen address or call `ftfy_typography::normalize_text` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port ftfy-typography` to check this endpoint against Python.

[ftfy 6.3.1](https://pypi.org/project/ftfy/6.3.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

曲線引用符と改行コードを正規化。Python原版の `ftfy.fixes.uncurl_quotes and fix_line_breaks` に対応します。Unicodeテキストの曲線引用符を直線に置き換え、続けて改行をLFにそろえます。

ワークスペースのルートで起動

```sh
cargo run --locked -p ftfy-typography
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"“hello”\r\nworld"}' \
  http://127.0.0.1:8158/normalize-text
```

応答例

```json
"\"hello\"\nworld"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `ftfy_typography::normalize_text` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port ftfy-typography` を付けると単体で検証できます。

[ftfy 6.3.1](https://pypi.org/project/ftfy/6.3.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

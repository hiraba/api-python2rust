# bibtexparser-author-names

[English](#english) · [日本語](#日本語)

## English

Normalize simple BibTeX author names. The reference is `bibtexparser.customization.getnames`. Handles alphabetic given and family names with optional single comma. Braced names, suffixes and surname particles are outside the supported grammar.

From the workspace root

```sh
cargo run --locked -p bibtexparser-author-names
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"names":["Ada Lovelace","Hopper, Grace Brewster"]}' \
  http://127.0.0.1:8331/author-names
```

Example response

```json
["Lovelace, Ada","Hopper, Grace Brewster"]
```

Use `BIND_ADDR` to set the listen address or call `bibtexparser_author_names::author_names` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port bibtexparser-author-names` to check this endpoint against Python.

[bibtexparser 1.4.4](https://pypi.org/project/bibtexparser/1.4.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

BibTeXの著者名を正規化。Python原版の `bibtexparser.customization.getnames` に対応します。英字名を姓・名の順に整えます。単一カンマを使う形式と空の項目に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p bibtexparser-author-names
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"names":["Ada Lovelace","Hopper, Grace Brewster"]}' \
  http://127.0.0.1:8331/author-names
```

応答例

```json
["Lovelace, Ada","Hopper, Grace Brewster"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `bibtexparser_author_names::author_names` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port bibtexparser-author-names` を付けると単体で検証できます。

[bibtexparser 1.4.4](https://pypi.org/project/bibtexparser/1.4.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

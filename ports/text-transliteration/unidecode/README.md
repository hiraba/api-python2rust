# unidecode-ascii

[English](#english) · [日本語](#日本語)

## English

Transliterate Unicode text to ASCII. The reference is `unidecode.unidecode`. Uses the pinned release’s character mappings with the default ignore policy for unmapped Unicode scalars. ASCII passes through unchanged.

From the workspace root

```sh
cargo run --locked -p unidecode-ascii
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"Café 東京"}' \
  http://127.0.0.1:8215/transliterate
```

Example response

```json
"Cafe Dong Jing "
```

Use `BIND_ADDR` to set the listen address or call `unidecode_ascii::transliterate` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port unidecode-ascii` to check this endpoint against Python.

The mappings come from Tomaz Solc’s Unidecode, based on Sean M. Burke’s Perl module `Text::Unidecode`. To regenerate the bundled character table, install Unidecode 1.4.0 and run `python generate_tables.py` from this directory.

[Unidecode 1.4.0](https://pypi.org/project/Unidecode/1.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Unicode文字列をASCII表記に変換。Python原版の `unidecode.unidecode` に対応します。固定版の文字対応表を使い、対応のないUnicode文字は標準設定に従って除外します。ASCII文字はそのまま返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p unidecode-ascii
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"Café 東京"}' \
  http://127.0.0.1:8215/transliterate
```

応答例

```json
"Cafe Dong Jing "
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `unidecode_ascii::transliterate` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port unidecode-ascii` を付けると単体で検証できます。

文字対応表の出典はTomaz SolcのUnidecodeで、Sean M. BurkeのPerlモジュール `Text::Unidecode` に由来します。同梱の文字対応表は、Unidecode 1.4.0をインストールし、このディレクトリで `python generate_tables.py` を実行すると再生成できます。

[Unidecode 1.4.0](https://pypi.org/project/Unidecode/1.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

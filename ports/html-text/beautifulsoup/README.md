# beautifulsoup-text

[English](#english) · [日本語](#日本語)

## English

Extract text from HTML5 documents with a separator and optional per-node whitespace stripping.

The Python reference is `BeautifulSoup(html, "html5lib").get_text(separator, strip)`. Supply UTF-8 document text in `html`. `strip` trims individual text nodes before joining nonempty nodes with `separator`. The default separator is empty and the default strip flag is false. Comments are omitted. Input HTML is limited to 64 KiB and output text to 4 MiB. This covers document text extraction with the HTML5 parser.

The Rust library entry point is `beautifulsoup_text::get_text`. The local HTTP adapter accepts `POST /get-text`. Start it from the workspace root.

```sh
cargo run --locked -p beautifulsoup-text
```

In a second terminal

```sh
curl --fail -H 'Content-Type: application/json' -d '{"html":"<p>Hello <b>world</b></p>","separator":" ","strip":true}' http://127.0.0.1:8023/get-text
```

Set `BIND_ADDR` to change the local address. Use Python 3.12 to run this port’s comparison from the workspace root.

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p beautifulsoup-text
.venv-libraries/bin/python tests/compare_libraries.py --port beautifulsoup-text
```

[Beautiful Soup 4.15.0](https://pypi.org/project/beautifulsoup4/4.15.0/) · [Rust example](src/lib.rs) · [API](https://www.crummy.com/software/BeautifulSoup/bs4/doc/#get-text) · [MIT](LICENSE)

## 日本語

HTML5文書からテキストを抽出。区切り文字と各テキストの空白除去を指定可能。

Python側の基準は `BeautifulSoup(html, "html5lib").get_text(separator, strip)` です。`html` はUTF-8の文書テキストです。`strip` は各テキストノードの両端の空白を除き、空でないノードを `separator` で連結します。区切り文字の既定は空、stripはfalseです。コメントは除外します。HTMLの上限は64 KiB、出力テキストの上限は4 MiBです。対象はHTML5パーサーによる文書本文の取得です。

Rustの呼び出し先は `beautifulsoup_text::get_text`、HTTPで試すパスは `POST /get-text` です。ワークスペースのルートから起動します。

```sh
cargo run --locked -p beautifulsoup-text
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' -d '{"html":"<p>Hello <b>world</b></p>","separator":" ","strip":true}' http://127.0.0.1:8023/get-text
```

`BIND_ADDR` で待受先を変更できます。Python 3.12を用意し、次のコマンドでこの移植と原版を比較できます。

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p beautifulsoup-text
.venv-libraries/bin/python tests/compare_libraries.py --port beautifulsoup-text
```

[Beautiful Soup 4.15.0](https://pypi.org/project/beautifulsoup4/4.15.0/) · [Rustの使用例](src/lib.rs) · [API](https://www.crummy.com/software/BeautifulSoup/bs4/doc/#get-text) · [MIT](LICENSE)

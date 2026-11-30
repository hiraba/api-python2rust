# nltk-ngrams

[English](#english) · [日本語](#日本語)

## English

Extract contiguous n-grams with optional left and right padding.

Supply string `tokens` and width `n` (0–128). `pad_left` and `pad_right` each add n−1 symbols for positive widths. Padding values default to null and can be set with `left_pad_symbol` and `right_pad_symbol`. With width zero, there is one empty n-gram at each token boundary. Output is limited to 100,000 token slots (or empty n-grams) and 4 MiB of token text.

The Rust library entry point is `nltk_ngrams::ngrams`. The local HTTP adapter accepts `POST /ngrams`. Start it from the workspace root.

```sh
cargo run --locked -p nltk-ngrams
```

In a second terminal

```sh
curl --fail -H 'Content-Type: application/json' -d '{"tokens":["月","火","水"],"n":2}' http://127.0.0.1:8022/ngrams
```

Set `BIND_ADDR` to change the local address. Use Python 3.12 to run this port’s comparison from the workspace root.

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p nltk-ngrams
.venv-libraries/bin/python tests/compare_libraries.py --port nltk-ngrams
```

[NLTK 3.10.4](https://pypi.org/project/nltk/3.10.4/) · [Rust example](src/lib.rs) · [API](https://www.nltk.org/api/nltk.util.html#nltk.util.ngrams) · [Apache-2.0](LICENSE)

## 日本語

トークン列からn-gramを生成。左右のパディングを指定可能。

`tokens` に文字列配列、`n` に幅（0〜128）を指定します。正の幅で `pad_left`・`pad_right` を有効にすると、それぞれn−1個の記号を足します。記号は既定でnull、`left_pad_symbol` と `right_pad_symbol` で変更できます。幅0では各境界に空のn-gramができます。出力はトークンの延べ要素（幅0なら空配列）100,000個、文字列4 MiBまでです。

Rustの呼び出し先は `nltk_ngrams::ngrams`、HTTPで試すパスは `POST /ngrams` です。ワークスペースのルートから起動します。

```sh
cargo run --locked -p nltk-ngrams
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' -d '{"tokens":["月","火","水"],"n":2}' http://127.0.0.1:8022/ngrams
```

`BIND_ADDR` で待受先を変更できます。Python 3.12を用意し、次のコマンドでこの移植と原版を比較できます。

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p nltk-ngrams
.venv-libraries/bin/python tests/compare_libraries.py --port nltk-ngrams
```

[NLTK 3.10.4](https://pypi.org/project/nltk/3.10.4/) · [Rustの使用例](src/lib.rs) · [API](https://www.nltk.org/api/nltk.util.html#nltk.util.ngrams) · [Apache-2.0](LICENSE)

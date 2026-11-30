# pandas-factorize

[English](#english) · [日本語](#日本語)

## English

Encode an array of strings and nulls into integer codes and unique values.

Use strings and JSON null. The default preserves first-seen order and assigns −1 to missing values. Set `sort: true` for sorted uniques or `use_na_sentinel: false` to include null as a category. Output has `codes` and `uniques` arrays.

The Rust library entry point is `pandas_factorize::factorize`. The local HTTP adapter accepts `POST /factorize`. Start it from the workspace root.

```sh
cargo run --locked -p pandas-factorize
```

In a second terminal

```sh
curl --fail -H 'Content-Type: application/json' -d '{"values":["west",null,"east","west"],"sort":true}' http://127.0.0.1:8015/factorize
```

Set `BIND_ADDR` to change the local address. Use Python 3.12 to run this port’s comparison from the workspace root.

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p pandas-factorize
.venv-libraries/bin/python tests/compare_libraries.py --port pandas-factorize
```

[pandas 3.1.1](https://pypi.org/project/pandas/3.1.1/) · [Rust example](src/lib.rs) · [API](https://pandas.pydata.org/docs/reference/api/pandas.factorize.html) · [BSD-3-Clause](LICENSE)

## 日本語

文字列とnullの配列からカテゴリ番号と一意な値を取得。

入力は文字列とnullです。既定では出現順に番号を割り当て、欠損値は−1になります。`sort: true` で一意な値をソートし、`use_na_sentinel: false` でnullもカテゴリに含めます。応答は `codes` と `uniques` の2配列です。

Rustの呼び出し先は `pandas_factorize::factorize`、HTTPで試すパスは `POST /factorize` です。ワークスペースのルートから起動します。

```sh
cargo run --locked -p pandas-factorize
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' -d '{"values":["west",null,"east","west"],"sort":true}' http://127.0.0.1:8015/factorize
```

`BIND_ADDR` で待受先を変更できます。Python 3.12を用意し、次のコマンドでこの移植と原版を比較できます。

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p pandas-factorize
.venv-libraries/bin/python tests/compare_libraries.py --port pandas-factorize
```

[pandas 3.1.1](https://pypi.org/project/pandas/3.1.1/) · [Rustの使用例](src/lib.rs) · [API](https://pandas.pydata.org/docs/reference/api/pandas.factorize.html) · [BSD-3-Clause](LICENSE)

# sympy-divisors

[English](#english) · [日本語](#日本語)

## English

Enumerate the positive divisors of signed 32-bit integers, optionally excluding the number itself.

Supply `n` in the signed 32-bit range. Results are sorted positive divisors of its absolute value. Zero has an empty result. `proper: true` excludes the absolute value itself.

The Rust library entry point is `sympy_divisors::divisors`. The local HTTP adapter accepts `POST /divisors`. Start it from the workspace root.

```sh
cargo run --locked -p sympy-divisors
```

In a second terminal

```sh
curl --fail -H 'Content-Type: application/json' -d '{"n":-36,"proper":true}' http://127.0.0.1:8020/divisors
```

Set `BIND_ADDR` to change the local address. Use Python 3.12 to run this port’s comparison from the workspace root.

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p sympy-divisors
.venv-libraries/bin/python tests/compare_libraries.py --port sympy-divisors
```

[SymPy 1.14.0](https://pypi.org/project/sympy/1.14.0/) · [Rust example](src/lib.rs) · [API](https://docs.sympy.org/latest/modules/ntheory.html) · [BSD-3-Clause](LICENSE)

## 日本語

32ビット符号付き整数の正の約数を列挙。真の約数だけの取得にも対応。

`n` は32ビット符号付き整数です。絶対値の正の約数を昇順で返し、0の結果は空配列です。`proper: true` は絶対値そのものを除きます。

Rustの呼び出し先は `sympy_divisors::divisors`、HTTPで試すパスは `POST /divisors` です。ワークスペースのルートから起動します。

```sh
cargo run --locked -p sympy-divisors
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' -d '{"n":-36,"proper":true}' http://127.0.0.1:8020/divisors
```

`BIND_ADDR` で待受先を変更できます。Python 3.12を用意し、次のコマンドでこの移植と原版を比較できます。

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p sympy-divisors
.venv-libraries/bin/python tests/compare_libraries.py --port sympy-divisors
```

[SymPy 1.14.0](https://pypi.org/project/sympy/1.14.0/) · [Rustの使用例](src/lib.rs) · [API](https://docs.sympy.org/latest/modules/ntheory.html) · [BSD-3-Clause](LICENSE)

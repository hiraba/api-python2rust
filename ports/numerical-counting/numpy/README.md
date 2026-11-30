# numpy-bincount

[English](#english) · [日本語](#日本語)

## English

Count nonnegative integer values, with optional weights and a minimum bin count.

Input `x` is a one-dimensional array of nonnegative indices. `minlength` defaults to zero. With `weights`, bins contain sums of floating-point weights. Without weights they contain integer counts. The maximum output is 100,000 bins.

The Rust library entry point is `numpy_bincount::bincount`. The local HTTP adapter accepts `POST /bincount`. Start it from the workspace root.

```sh
cargo run --locked -p numpy-bincount
```

In a second terminal

```sh
curl --fail -H 'Content-Type: application/json' -d '{"x":[1,3,1],"minlength":5}' http://127.0.0.1:8014/bincount
```

Set `BIND_ADDR` to change the local address. Use Python 3.12 to run this port’s comparison from the workspace root.

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p numpy-bincount
.venv-libraries/bin/python tests/compare_libraries.py --port numpy-bincount
```

[NumPy 2.5.5](https://pypi.org/project/numpy/2.5.5/) · [Rust example](src/lib.rs) · [API](https://numpy.org/doc/stable/reference/generated/numpy.bincount.html) · [BSD-3-Clause](LICENSE)

## 日本語

非負整数の出現回数を集計。重みと最小ビン数を指定可能。

`x` は非負整数の1次元配列です。`minlength` の既定は0。重みを省くと整数の件数、`weights` を渡すと重みの合計を返します。出力は最大100,000ビンです。

Rustの呼び出し先は `numpy_bincount::bincount`、HTTPで試すパスは `POST /bincount` です。ワークスペースのルートから起動します。

```sh
cargo run --locked -p numpy-bincount
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' -d '{"x":[1,3,1],"minlength":5}' http://127.0.0.1:8014/bincount
```

`BIND_ADDR` で待受先を変更できます。Python 3.12を用意し、次のコマンドでこの移植と原版を比較できます。

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p numpy-bincount
.venv-libraries/bin/python tests/compare_libraries.py --port numpy-bincount
```

[NumPy 2.5.5](https://pypi.org/project/numpy/2.5.5/) · [Rustの使用例](src/lib.rs) · [API](https://numpy.org/doc/stable/reference/generated/numpy.bincount.html) · [BSD-3-Clause](LICENSE)

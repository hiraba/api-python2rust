# scipy-distance

[English](#english) · [日本語](#日本語)

## English

Compute weighted Euclidean and Manhattan distances for equal-length vectors.

Choose `metric: "euclidean"` or `"cityblock"`. Supply equal-length finite real vectors `u` and `v`. Optional `w` supplies one nonnegative weight per coordinate. The response is a single number. Shape mismatches, invalid weights and nonfinite results return 422.

The Rust library entry point is `scipy_distance::distance`. The local HTTP adapter accepts `POST /distance`. Start it from the workspace root.

```sh
cargo run --locked -p scipy-distance
```

In a second terminal

```sh
curl --fail -H 'Content-Type: application/json' -d '{"metric":"euclidean","u":[0,0],"v":[3,4]}' http://127.0.0.1:8016/distance
```

Set `BIND_ADDR` to change the local address. Use Python 3.12 to run this port’s comparison from the workspace root.

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p scipy-distance
.venv-libraries/bin/python tests/compare_libraries.py --port scipy-distance
```

[SciPy 1.18.1](https://pypi.org/project/scipy/1.18.1/) · [Rust example](src/lib.rs) · [API](https://docs.scipy.org/doc/scipy/reference/spatial.distance.html) · [BSD-3-Clause](LICENSE)

## 日本語

同じ長さのベクトルで重み付きユークリッド距離・マンハッタン距離を計算。

`metric` には `euclidean` または `cityblock` を指定します。`u` と `v` は同じ長さの有限実数ベクトルです。`w` は各座標に対する非負の重みです。結果は数値1個です。長さの不一致、不正な重み、有限範囲を超える結果は422です。

Rustの呼び出し先は `scipy_distance::distance`、HTTPで試すパスは `POST /distance` です。ワークスペースのルートから起動します。

```sh
cargo run --locked -p scipy-distance
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' -d '{"metric":"euclidean","u":[0,0],"v":[3,4]}' http://127.0.0.1:8016/distance
```

`BIND_ADDR` で待受先を変更できます。Python 3.12を用意し、次のコマンドでこの移植と原版を比較できます。

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p scipy-distance
.venv-libraries/bin/python tests/compare_libraries.py --port scipy-distance
```

[SciPy 1.18.1](https://pypi.org/project/scipy/1.18.1/) · [Rustの使用例](src/lib.rs) · [API](https://docs.scipy.org/doc/scipy/reference/spatial.distance.html) · [BSD-3-Clause](LICENSE)

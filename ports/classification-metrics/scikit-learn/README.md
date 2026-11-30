# sklearn-confusion

[English](#english) · [日本語](#日本語)

## English

Build confusion matrices for integer classes with label selection and normalization.

Rows correspond to `y_true`, columns to `y_pred`. Use nonempty, equal-length integer arrays. By default labels are the sorted union. An explicit `labels` array selects and orders distinct classes. `normalize` accepts null (counts), `"true"` (rows), `"pred"` (columns) or `"all"` (total). Empty denominators produce zero. Up to 512 labels are supported, with unit sample weights.

The Rust library entry point is `sklearn_confusion::confusion_matrix`. The local HTTP adapter accepts `POST /confusion-matrix`. Start it from the workspace root.

```sh
cargo run --locked -p sklearn-confusion
```

In a second terminal

```sh
curl --fail -H 'Content-Type: application/json' -d '{"y_true":[0,1,1,2],"y_pred":[0,0,1,2]}' http://127.0.0.1:8017/confusion-matrix
```

Set `BIND_ADDR` to change the local address. Use Python 3.12 to run this port’s comparison from the workspace root.

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p sklearn-confusion
.venv-libraries/bin/python tests/compare_libraries.py --port sklearn-confusion
```

[scikit-learn 1.9.1](https://pypi.org/project/scikit-learn/1.9.1/) · [Rust example](src/lib.rs) · [API](https://scikit-learn.org/stable/modules/generated/sklearn.metrics.confusion_matrix.html) · [BSD-3-Clause](LICENSE)

## 日本語

整数クラスの混同行列を作成。ラベルの選択・並べ替えと正規化に対応。

行が正解、列が予測です。`y_true` と `y_pred` に同じ長さの空でない整数配列を渡します。既定は両配列に現れるラベルの昇順、`labels` で対象クラスと順序を指定できます。`normalize` はnullが件数、文字列の `true` が行、`pred` が列、`all` が全体による正規化です。分母が0なら0になります。クラスは最大512、各サンプルの重みは1です。

Rustの呼び出し先は `sklearn_confusion::confusion_matrix`、HTTPで試すパスは `POST /confusion-matrix` です。ワークスペースのルートから起動します。

```sh
cargo run --locked -p sklearn-confusion
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' -d '{"y_true":[0,1,1,2],"y_pred":[0,0,1,2]}' http://127.0.0.1:8017/confusion-matrix
```

`BIND_ADDR` で待受先を変更できます。Python 3.12を用意し、次のコマンドでこの移植と原版を比較できます。

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p sklearn-confusion
.venv-libraries/bin/python tests/compare_libraries.py --port sklearn-confusion
```

[scikit-learn 1.9.1](https://pypi.org/project/scikit-learn/1.9.1/) · [Rustの使用例](src/lib.rs) · [API](https://scikit-learn.org/stable/modules/generated/sklearn.metrics.confusion_matrix.html) · [BSD-3-Clause](LICENSE)

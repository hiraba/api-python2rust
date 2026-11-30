# matplotlib-colors

[English](#english) · [日本語](#日本語)

## English

Convert batches of normalized RGB triples to HSV and back.

Choose `rgb_to_hsv` or `hsv_to_rgb` in `direction`. Each entry of `colors` must contain three finite channels between 0 and 1, including hue. The result preserves batch order. At the pinned version an empty RGB batch is invalid, while an empty HSV batch maps to an empty result.

The Rust library entry point is `matplotlib_colors::convert`. The local HTTP adapter accepts `POST /colors`. Start it from the workspace root.

```sh
cargo run --locked -p matplotlib-colors
```

In a second terminal

```sh
curl --fail -H 'Content-Type: application/json' -d '{"direction":"rgb_to_hsv","colors":[[1,0,0],[0.2,0.4,0.6]]}' http://127.0.0.1:8021/colors
```

Set `BIND_ADDR` to change the local address. Use Python 3.12 to run this port’s comparison from the workspace root.

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p matplotlib-colors
.venv-libraries/bin/python tests/compare_libraries.py --port matplotlib-colors
```

[Matplotlib 3.11.2](https://pypi.org/project/matplotlib/3.11.2/) · [Rust example](src/lib.rs) · [API](https://matplotlib.org/stable/api/colors_api.html) · [Matplotlib](LICENSE)

## 日本語

0〜1のRGB・HSVの色を一括で相互変換。

`direction` は `rgb_to_hsv` または `hsv_to_rgb` です。`colors` の各要素は3チャンネルで、色相も含めて0〜1の有限実数を指定します。出力順は入力順です。固定した原版ではRGBの空配列はエラー、HSVの空配列は空配列になります。

Rustの呼び出し先は `matplotlib_colors::convert`、HTTPで試すパスは `POST /colors` です。ワークスペースのルートから起動します。

```sh
cargo run --locked -p matplotlib-colors
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' -d '{"direction":"rgb_to_hsv","colors":[[1,0,0],[0.2,0.4,0.6]]}' http://127.0.0.1:8021/colors
```

`BIND_ADDR` で待受先を変更できます。Python 3.12を用意し、次のコマンドでこの移植と原版を比較できます。

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p matplotlib-colors
.venv-libraries/bin/python tests/compare_libraries.py --port matplotlib-colors
```

[Matplotlib 3.11.2](https://pypi.org/project/matplotlib/3.11.2/) · [Rustの使用例](src/lib.rs) · [API](https://matplotlib.org/stable/api/colors_api.html) · [Matplotlib](LICENSE)

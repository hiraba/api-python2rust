# pillow-orientation

[English](#english) · [日本語](#日本語)

## English

Mirror and flip PNGs while preserving decoded RGBA pixels.

Send an 8-bit grayscale, grayscale-alpha, RGB or RGBA PNG body with `Content-Type: image/png` to `POST /mirror` (left/right) or `POST /flip` (top/bottom). The response is an 8-bit RGBA PNG. Compatibility is defined on decoded RGBA pixels; metadata and compression are discarded. Limits are 4 MiB of input, 2048 pixels per side and two simultaneous transforms. Excess concurrent requests return 503.

The Rust library entry point is `pillow_orientation::transform_png`. The local HTTP adapter accepts `POST /mirror`. Start it from the workspace root.

```sh
cargo run --locked -p pillow-orientation
```

In a second terminal

```sh
curl --fail -H 'Content-Type: image/png' --data-binary @ports/image-orientation/pillow/sample.png http://127.0.0.1:8019/mirror -o mirrored.png
```

Set `BIND_ADDR` to change the local address. Use Python 3.12 to run this port’s comparison from the workspace root.

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p pillow-orientation
.venv-libraries/bin/python tests/compare_libraries.py --port pillow-orientation
```

[Pillow 13.0.0](https://pypi.org/project/Pillow/13.0.0/) · [Rust example](src/lib.rs) · [API](https://pillow.readthedocs.io/en/stable/reference/ImageOps.html) · [MIT-CMU](LICENSE)

## 日本語

アルファ値を含むPNGの画素を左右・上下に反転。

8ビットのグレースケール、グレースケール＋アルファ、RGB、RGBAのPNGを `Content-Type: image/png` で送信します。`POST /mirror` は左右反転、`POST /flip` は上下反転。応答は8ビットRGBAのPNGです。照合対象は復号後の全画素で、メタデータと圧縮設定は引き継ぎません。入力は4 MiB・各辺2048画素まで、同時処理は2件までです。混雑時は503を返します。

Rustの呼び出し先は `pillow_orientation::transform_png`、HTTPで試すパスは `POST /mirror` です。ワークスペースのルートから起動します。

```sh
cargo run --locked -p pillow-orientation
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: image/png' --data-binary @ports/image-orientation/pillow/sample.png http://127.0.0.1:8019/mirror -o mirrored.png
```

`BIND_ADDR` で待受先を変更できます。Python 3.12を用意し、次のコマンドでこの移植と原版を比較できます。

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p pillow-orientation
.venv-libraries/bin/python tests/compare_libraries.py --port pillow-orientation
```

[Pillow 13.0.0](https://pypi.org/project/Pillow/13.0.0/) · [Rustの使用例](src/lib.rs) · [API](https://pillow.readthedocs.io/en/stable/reference/ImageOps.html) · [MIT-CMU](LICENSE)

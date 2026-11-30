# thumbor-fit

[English](#english) · [日本語](#日本語)

## English

Use `GET /unsafe/fit-in/{width}x{height}/{filename}`. Set `IMAGE_ROOT` to a directory of PNGs to serve; otherwise `demo.png` is generated in memory. The response is a PNG. Small images keep their original dimensions. The unsigned `unsafe` URL prefix follows Thumbor's local testing convention.

The supported box is 1–4096 pixels per side. Input dimensions are limited to 8192 pixels per side, with a 128 MiB decoder allocation budget. Unknown files return 404. Bad bounds return 400. This subset covers local PNG files; the Rust and Pillow resamplers can yield different pixels along edges. The comparison checks dimensions and corner colors for landscape, portrait and small images.

Start the server

```sh
cargo run --locked -p thumbor-fit
```

In a second terminal

```sh
curl 'http://127.0.0.1:8006/unsafe/fit-in/120x80/demo.png' -o resized.png
```

Set `BIND_ADDR` to change the default address, `127.0.0.1:8006`. Run the live Python comparison from the repository root.

```sh
sh tests/run_catalog_comparison.sh thumbor
```

[thumbor/thumbor](https://github.com/thumbor/thumbor/blob/3c8f2c5515f126a397ec8987fd5c4a98421c96be/docs/usage.md) · [MIT](LICENSE)

## 日本語

パスは `GET /unsafe/fit-in/{幅}x{高さ}/{ファイル名}` です。`IMAGE_ROOT` にPNGのディレクトリを指定します。省略時はメモリ上で生成した `demo.png` で試せます。小さい画像は拡大せず、結果をPNGで返します。`unsafe` はThumborのローカルテスト用の署名なしURLです。

指定できる枠は各辺1〜4096ピクセルです。入力の各辺は8192ピクセルまで、デコーダーのメモリ割当上限は128 MiBです。ファイルがなければ404、不正な枠は400を返します。対象はローカルPNGです。RustとPillowで境界付近の画素は異なる場合があるため、横長・縦長・小さな画像で寸法と四隅の色を照合します。

サーバーの起動

```sh
cargo run --locked -p thumbor-fit
```

別のターミナルから実行

```sh
curl 'http://127.0.0.1:8006/unsafe/fit-in/120x80/demo.png' -o resized.png
```

既定の待受先は `127.0.0.1:8006` です。`BIND_ADDR` で変更できます。原版との比較はリポジトリのルートから実行します。

```sh
sh tests/run_catalog_comparison.sh thumbor
```

[thumbor/thumbor](https://github.com/thumbor/thumbor/blob/3c8f2c5515f126a397ec8987fd5c4a98421c96be/docs/usage.md) · [MIT](LICENSE)

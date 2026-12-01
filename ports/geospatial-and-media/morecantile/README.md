# morecantile-quadkey

[English](#english) · [日本語](#日本語)

## English

Encode Web Mercator tile coordinates as a quadkey. The reference is `morecantile.TileMatrixSet.quadkey`. Accepts in-range x and y coordinates at zoom levels 1 through 24.

From the workspace root

```sh
cargo run --locked -p morecantile-quadkey
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"x":3,"y":5,"z":3}' \
  http://127.0.0.1:8346/quadkey
```

Example response

```json
"213"
```

Use `BIND_ADDR` to set the listen address or call `morecantile_quadkey::quadkey` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port morecantile-quadkey` to check this endpoint against Python.

[morecantile 7.1.0](https://pypi.org/project/morecantile/7.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

地図タイルの座標をquadkeyに変換。Python原版の `morecantile.TileMatrixSet.quadkey` に対応します。ズーム1〜24で範囲内のx・yを4分木のキーに符号化します。

ワークスペースのルートで起動

```sh
cargo run --locked -p morecantile-quadkey
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"x":3,"y":5,"z":3}' \
  http://127.0.0.1:8346/quadkey
```

応答例

```json
"213"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `morecantile_quadkey::quadkey` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port morecantile-quadkey` を付けると単体で検証できます。

[morecantile 7.1.0](https://pypi.org/project/morecantile/7.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

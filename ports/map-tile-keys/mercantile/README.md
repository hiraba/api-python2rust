# mercantile-quadkey

[English](#english) · [日本語](#日本語)

## English

Encode map tile coordinates as a quadkey. The reference is `mercantile.quadkey`. Accepts valid XYZ tile coordinates at zoom 0–32, with the root tile encoded as an empty string.

From the workspace root

```sh
cargo run --locked -p mercantile-quadkey
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"x":3,"y":5,"z":3}' \
  http://127.0.0.1:8166/quadkey
```

Example response

```json
"213"
```

Use `BIND_ADDR` to set the listen address or call `mercantile_quadkey::quadkey` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port mercantile-quadkey` to check this endpoint against Python.

[mercantile 1.2.1](https://pypi.org/project/mercantile/1.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

地図タイル座標をクアッドキーに変換。Python原版の `mercantile.quadkey` に対応します。ズーム0〜32のXYZタイル座標を受け取り、ルートタイルを空文字列で表します。

ワークスペースのルートで起動

```sh
cargo run --locked -p mercantile-quadkey
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"x":3,"y":5,"z":3}' \
  http://127.0.0.1:8166/quadkey
```

応答例

```json
"213"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `mercantile_quadkey::quadkey` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port mercantile-quadkey` を付けると単体で検証できます。

[mercantile 1.2.1](https://pypi.org/project/mercantile/1.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

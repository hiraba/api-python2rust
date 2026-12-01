# geohash2-cell

[English](#english) · [日本語](#日本語)

## English

Encode geographic cells and recover their bounds. The reference is `geohash2.encode and decode_exactly`. Uses latitude/longitude in degrees and precision 1–12. Returns the hash, center latitude/longitude and both half-widths in degrees.

From the workspace root

```sh
cargo run --locked -p geohash2-cell
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"latitude":35.68,"longitude":139.76,"precision":6}' \
  http://127.0.0.1:8221/geohash-cell
```

Example response

```json
["xn76ur",35.68084716796875,139.7625732421875,0.00274658203125,0.0054931640625]
```

Use `BIND_ADDR` to set the listen address or call `geohash2_cell::geohash_cell` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port geohash2-cell` to check this endpoint against Python.

[geohash2 1.1](https://pypi.org/project/geohash2/1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

地理座標をジオハッシュに変換し範囲を求める。Python原版の `geohash2.encode and decode_exactly` に対応します。緯度・経度と1〜12の精度を指定し、ハッシュ、中心の緯度・経度、各方向の半幅を度で返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p geohash2-cell
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"latitude":35.68,"longitude":139.76,"precision":6}' \
  http://127.0.0.1:8221/geohash-cell
```

応答例

```json
["xn76ur",35.68084716796875,139.7625732421875,0.00274658203125,0.0054931640625]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `geohash2_cell::geohash_cell` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port geohash2-cell` を付けると単体で検証できます。

[geohash2 1.1](https://pypi.org/project/geohash2/1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

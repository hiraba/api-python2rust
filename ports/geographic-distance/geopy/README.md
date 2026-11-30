# geopy-great-circle

[English](#english) · [日本語](#日本語)

## English

Compute spherical great-circle distances. The reference is `geopy.distance.great_circle`. Inputs are latitude/longitude pairs in degrees. Uses geopy's mean Earth radius of 6371.009 km. Longitude is limited to ±180 degrees.

From the workspace root

```sh
cargo run --locked -p geopy-great-circle
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"from":[35.68,139.76],"to":[34.69,135.5]}' \
  http://127.0.0.1:8098/kilometers
```

Example response

```json
402.4523172255343
```

Use `BIND_ADDR` to set the listen address or call `geopy_great_circle::kilometers` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port geopy-great-circle` to check this endpoint against Python.

[geopy 2.5.0](https://pypi.org/project/geopy/2.5.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

球面上の大円距離を計算。Python原版の `geopy.distance.great_circle` に対応します。緯度・経度を度数で指定し、geopyの平均地球半径6371.009 kmで計算します。経度は±180度以内です。

ワークスペースのルートで起動

```sh
cargo run --locked -p geopy-great-circle
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"from":[35.68,139.76],"to":[34.69,135.5]}' \
  http://127.0.0.1:8098/kilometers
```

応答例

```json
402.4523172255343
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `geopy_great_circle::kilometers` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port geopy-great-circle` を付けると単体で検証できます。

[geopy 2.5.0](https://pypi.org/project/geopy/2.5.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

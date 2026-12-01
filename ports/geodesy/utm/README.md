# utm-zone

[English](#english) · [日本語](#日本語)

## English

Determine the UTM zone and latitude band. The reference is `utm.latlon_to_zone_number / latitude_to_zone_letter`. Accepts latitudes from 80°S through 84°N, wraps longitude and applies the Norway and Svalbard exceptions.

From the workspace root

```sh
cargo run --locked -p utm-zone
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"latitude":78,"longitude":20}' \
  http://127.0.0.1:8286/zone
```

Example response

```json
[33,"X"]
```

Use `BIND_ADDR` to set the listen address or call `utm_zone::zone` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port utm-zone` to check this endpoint against Python.

[utm 0.9.0](https://pypi.org/project/utm/0.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

UTMゾーンと緯度帯を判定。Python原版の `utm.latlon_to_zone_number / latitude_to_zone_letter` に対応します。南緯80度から北緯84度までの緯度、経度の折り返し、ノルウェーとスヴァールバルの特例に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p utm-zone
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"latitude":78,"longitude":20}' \
  http://127.0.0.1:8286/zone
```

応答例

```json
[33,"X"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `utm_zone::zone` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port utm-zone` を付けると単体で検証できます。

[utm 0.9.0](https://pypi.org/project/utm/0.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

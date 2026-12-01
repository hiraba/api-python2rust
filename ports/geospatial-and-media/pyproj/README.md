# pyproj-web-mercator

[English](#english) · [日本語](#日本語)

## English

Project WGS84 coordinates to Web Mercator. The reference is `pyproj.Transformer.transform`. Returns EPSG:3857 metres for longitude in [-180,180] and latitude within the normal web-tile extent.

From the workspace root

```sh
cargo run --locked -p pyproj-web-mercator
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"longitude":139.75,"latitude":35.68}' \
  http://127.0.0.1:8344/web-mercator
```

Example response

```json
[15556898.838359982,4256678.731903624]
```

Use `BIND_ADDR` to set the listen address or call `pyproj_web_mercator::web_mercator` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port pyproj-web-mercator` to check this endpoint against Python.

[pyproj 3.8.0](https://pypi.org/project/pyproj/3.8.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

WGS84座標をWebメルカトルに投影。Python原版の `pyproj.Transformer.transform` に対応します。経度は±180度、緯度は通常のウェブ地図の範囲を受け取り、EPSG:3857のメートル座標を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pyproj-web-mercator
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"longitude":139.75,"latitude":35.68}' \
  http://127.0.0.1:8344/web-mercator
```

応答例

```json
[15556898.838359982,4256678.731903624]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pyproj_web_mercator::web_mercator` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port pyproj-web-mercator` を付けると単体で検証できます。

[pyproj 3.8.0](https://pypi.org/project/pyproj/3.8.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# xyzservices-tile-url

[English](#english) · [日本語](#日本語)

## English

Build map tile URLs. The reference is `xyzservices.TileProvider.build_url`. Expands x, y, z, r and s for a provider template with explicit tile coordinates, scale and one or more subdomains.

From the workspace root

```sh
cargo run --locked -p xyzservices-tile-url
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"template":"https://{s}.example.org/{z}/{x}/{y}{r}.png","x":3,"y":5,"z":4,"scale":"@2x","subdomains":["a","b"]}' \
  http://127.0.0.1:8345/tile-url
```

Example response

```json
"https://a.example.org/4/3/5@2x.png"
```

Use `BIND_ADDR` to set the listen address or call `xyzservices_tile_url::tile_url` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port xyzservices-tile-url` to check this endpoint against Python.

[xyzservices 2026.9.1](https://pypi.org/project/xyzservices/2026.9.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

地図タイルURLを生成。Python原版の `xyzservices.TileProvider.build_url` に対応します。プロバイダーのテンプレートにタイル座標、倍率、最初のサブドメインを適用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p xyzservices-tile-url
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"template":"https://{s}.example.org/{z}/{x}/{y}{r}.png","x":3,"y":5,"z":4,"scale":"@2x","subdomains":["a","b"]}' \
  http://127.0.0.1:8345/tile-url
```

応答例

```json
"https://a.example.org/4/3/5@2x.png"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `xyzservices_tile_url::tile_url` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port xyzservices-tile-url` を付けると単体で検証できます。

[xyzservices 2026.9.1](https://pypi.org/project/xyzservices/2026.9.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

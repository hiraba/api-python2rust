# folium-bounds

[English](#english) · [日本語](#日本語)

## English

Find bounds of nested map coordinates. The reference is `folium.utilities.get_bounds`. Accepts nested coordinate arrays with numeric pairs or triples. Set lonlat to exchange output axes. Empty input returns null bounds.

From the workspace root

```sh
cargo run --locked -p folium-bounds
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"locations":[[[139,35],[140,37]],[[138,36]]],"lonlat":true}' \
  http://127.0.0.1:8097/bounds
```

Example response

```json
[[35,138],[37,140]]
```

Use `BIND_ADDR` to set the listen address or call `folium_bounds::bounds` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port folium-bounds` to check this endpoint against Python.

[folium 1.0.0](https://pypi.org/project/folium/1.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

入れ子の地図座標から境界を算出。Python原版の `folium.utilities.get_bounds` に対応します。数値のペアまたは3要素の座標を入れ子の配列で指定します。lonlatで出力軸を交換できます。空配列の境界はnullです。

ワークスペースのルートで起動

```sh
cargo run --locked -p folium-bounds
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"locations":[[[139,35],[140,37]],[[138,36]]],"lonlat":true}' \
  http://127.0.0.1:8097/bounds
```

応答例

```json
[[35,138],[37,140]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `folium_bounds::bounds` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port folium-bounds` を付けると単体で検証できます。

[folium 1.0.0](https://pypi.org/project/folium/1.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# haversine-great-circle

[English](#english) · [日本語](#日本語)

## English

Measure great-circle distance. The reference is `haversine.haversine`. Accepts latitude/longitude pairs in degrees and km, m, mi or nmi for the result.

From the workspace root

```sh
cargo run --locked -p haversine-great-circle
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"start":[0,0],"end":[0,90],"unit":"km"}' \
  http://127.0.0.1:8407/great-circle
```

Example response

```json
10007.55722101796
```

Use `BIND_ADDR` to set the listen address or call `haversine_great_circle::great_circle` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port haversine-great-circle` to check this endpoint against Python.

[haversine 2.9.0](https://pypi.org/project/haversine/2.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

大円距離を計算。Python原版の `haversine.haversine` に対応します。緯度・経度を度数で受け取り、km・m・mi・nmiで返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p haversine-great-circle
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"start":[0,0],"end":[0,90],"unit":"km"}' \
  http://127.0.0.1:8407/great-circle
```

応答例

```json
10007.55722101796
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `haversine_great_circle::great_circle` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port haversine-great-circle` を付けると単体で検証できます。

[haversine 2.9.0](https://pypi.org/project/haversine/2.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

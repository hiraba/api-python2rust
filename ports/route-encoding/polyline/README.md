# polyline-encode

[English](#english) · [日本語](#日本語)

## English

Encode a geographic route as a polyline. The reference is `polyline.encode`. Encodes ordered (latitude, longitude) pairs with precision 0–8, rounding half away from zero and encoding coordinate deltas.

From the workspace root

```sh
cargo run --locked -p polyline-encode
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"points":[[38.5,-120.2],[40.7,-120.95],[43.252,-126.453]],"precision":5}' \
  http://127.0.0.1:8222/encode-route
```

Example response

```json
"_p~iF~ps|U_ulLnnqC_mqNvxq`@"
```

Use `BIND_ADDR` to set the listen address or call `polyline_encode::encode_route` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port polyline-encode` to check this endpoint against Python.

[polyline 2.0.5](https://pypi.org/project/polyline/2.0.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

地理座標の経路をポリラインに符号化。Python原版の `polyline.encode` に対応します。緯度・経度の組を順に受け取り、精度0〜8で丸めて座標差分を符号化します。ちょうど半分の値は絶対値が大きい方に丸めます。

ワークスペースのルートで起動

```sh
cargo run --locked -p polyline-encode
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"points":[[38.5,-120.2],[40.7,-120.95],[43.252,-126.453]],"precision":5}' \
  http://127.0.0.1:8222/encode-route
```

応答例

```json
"_p~iF~ps|U_ulLnnqC_mqNvxq`@"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `polyline_encode::encode_route` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port polyline-encode` を付けると単体で検証できます。

[polyline 2.0.5](https://pypi.org/project/polyline/2.0.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

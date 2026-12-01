# msgpack-pack

[English](#english) · [日本語](#日本語)

## English

Encode MessagePack scalars and arrays. The reference is `msgpack.packb`. Supports nulls, booleans, signed and unsigned 64-bit integers, float64 values, UTF-8 strings and nested arrays up to 64 levels.

From the workspace root

```sh
cargo run --locked -p msgpack-pack
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":[1,-45,"猫",true,null]}' \
  http://127.0.0.1:8211/pack
```

Example response

```json
[149,1,208,211,163,231,140,171,195,192]
```

Use `BIND_ADDR` to set the listen address or call `msgpack_pack::pack` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port msgpack-pack` to check this endpoint against Python.

[msgpack 1.2.4](https://pypi.org/project/msgpack/1.2.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

スカラー値と配列をMessagePackに符号化。Python原版の `msgpack.packb` に対応します。null・真偽値・64ビット整数・倍精度浮動小数点・UTF-8文字列・最大64段の入れ子配列を符号化します。

ワークスペースのルートで起動

```sh
cargo run --locked -p msgpack-pack
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":[1,-45,"猫",true,null]}' \
  http://127.0.0.1:8211/pack
```

応答例

```json
[149,1,208,211,163,231,140,171,195,192]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `msgpack_pack::pack` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port msgpack-pack` を付けると単体で検証できます。

[msgpack 1.2.4](https://pypi.org/project/msgpack/1.2.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

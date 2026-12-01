# hpack-integer

[English](#english) · [日本語](#日本語)

## English

Encode HPACK prefix integers. The reference is `hpack.hpack.encode_integer`. Encodes unsigned 64-bit values with a prefix width from one to eight bits and returns the wire bytes.

From the workspace root

```sh
cargo run --locked -p hpack-integer
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":1337,"bits":5}' \
  http://127.0.0.1:8185/encode-integer
```

Example response

```json
[31,154,10]
```

Use `BIND_ADDR` to set the listen address or call `hpack_integer::encode_integer` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port hpack-integer` to check this endpoint against Python.

[hpack 4.2.0](https://pypi.org/project/hpack/4.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

HPACKのプレフィックス付き整数を符号化。Python原版の `hpack.hpack.encode_integer` に対応します。符号なし64ビット値と1〜8ビットのプレフィックス幅から、ワイヤ形式のバイト列を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p hpack-integer
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":1337,"bits":5}' \
  http://127.0.0.1:8185/encode-integer
```

応答例

```json
[31,154,10]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `hpack_integer::encode_integer` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port hpack-integer` を付けると単体で検証できます。

[hpack 4.2.0](https://pypi.org/project/hpack/4.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

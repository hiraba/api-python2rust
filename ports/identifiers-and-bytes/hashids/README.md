# hashids-encode-integers

[English](#english) · [日本語](#日本語)

## English

Encode an integer sequence with Hashids. The reference is `hashids.Hashids.encode`. Uses the default alphabet, empty salt and no minimum length for unsigned 64-bit numbers.

From the workspace root

```sh
cargo run --locked -p hashids-encode-integers
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"numbers":[1,2,3]}' \
  http://127.0.0.1:8317/encode-integers
```

Example response

```json
"o2fXhV"
```

Use `BIND_ADDR` to set the listen address or call `hashids_encode_integers::encode_integers` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port hashids-encode-integers` to check this endpoint against Python.

[hashids 1.3.1](https://pypi.org/project/hashids/1.3.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

整数列をHashidsで符号化。Python原版の `hashids.Hashids.encode` に対応します。既定アルファベット、空のソルト、最小長なしの設定で符号なし64ビット整数を扱います。

ワークスペースのルートで起動

```sh
cargo run --locked -p hashids-encode-integers
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"numbers":[1,2,3]}' \
  http://127.0.0.1:8317/encode-integers
```

応答例

```json
"o2fXhV"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `hashids_encode_integers::encode_integers` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port hashids-encode-integers` を付けると単体で検証できます。

[hashids 1.3.1](https://pypi.org/project/hashids/1.3.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# base58-check

[English](#english) · [日本語](#日本語)

## English

Encode byte payloads with Base58Check. The reference is `base58.b58encode_check`. Appends the four-byte double-SHA-256 checksum and uses the Bitcoin Base58 alphabet. Supports up to 4096 payload bytes.

From the workspace root

```sh
cargo run --locked -p base58-check
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"payload":[0,1,2,3,255]}' \
  http://127.0.0.1:8214/encode-check
```

Example response

```json
"1An6y3NqJeh"
```

Use `BIND_ADDR` to set the listen address or call `base58_check::encode_check` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port base58-check` to check this endpoint against Python.

[base58 2.1.1](https://pypi.org/project/base58/2.1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

バイト列をBase58Checkに符号化。Python原版の `base58.b58encode_check` に対応します。二重SHA-256の先頭4バイトを検査値として追加し、BitcoinのBase58アルファベットで符号化します。入力は4096バイトまでです。

ワークスペースのルートで起動

```sh
cargo run --locked -p base58-check
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"payload":[0,1,2,3,255]}' \
  http://127.0.0.1:8214/encode-check
```

応答例

```json
"1An6y3NqJeh"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `base58_check::encode_check` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port base58-check` を付けると単体で検証できます。

[base58 2.1.1](https://pypi.org/project/base58/2.1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

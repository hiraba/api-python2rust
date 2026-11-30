# transformers-byte-alphabet

[English](#english) · [日本語](#日本語)

## English

Map raw bytes into the GPT-2 tokenizer alphabet. The reference is `transformers.models.gpt2.tokenization_gpt2.bytes_to_unicode`. Converts arbitrary byte arrays into the reversible pre-BPE Unicode representation. It consumes no model files.

From the workspace root

```sh
cargo run --locked -p transformers-byte-alphabet
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[32,72,105,10,255]}' \
  http://127.0.0.1:8084/encode-bytes
```

Example response

```json
"ĠHiĊÿ"
```

Use `BIND_ADDR` to set the listen address or call `transformers_byte_alphabet::encode_bytes` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port transformers-byte-alphabet` to check this endpoint against Python.

[transformers 4.49.0](https://pypi.org/project/transformers/4.49.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

GPT-2トークナイザーのバイト・文字変換。Python原版の `transformers.models.gpt2.tokenization_gpt2.bytes_to_unicode` に対応します。任意のバイト配列をBPE前処理用の可逆なUnicode表現に変換します。モデルファイルは不要です。

ワークスペースのルートで起動

```sh
cargo run --locked -p transformers-byte-alphabet
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[32,72,105,10,255]}' \
  http://127.0.0.1:8084/encode-bytes
```

応答例

```json
"ĠHiĊÿ"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `transformers_byte_alphabet::encode_bytes` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port transformers-byte-alphabet` を付けると単体で検証できます。

[transformers 4.49.0](https://pypi.org/project/transformers/4.49.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# sqids-sequence-id

[English](#english) · [日本語](#日本語)

## English

Encode number sequences with Sqids. The reference is `sqids.Sqids.encode`. Uses the default alphabet, no blocklist and no minimum padding. Inputs must fit signed 64-bit nonnegative integers.

From the workspace root

```sh
cargo run --locked -p sqids-sequence-id
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"numbers":[1,2,3]}' \
  http://127.0.0.1:8319/sequence-id
```

Example response

```json
"86Rf07"
```

Use `BIND_ADDR` to set the listen address or call `sqids_sequence_id::sequence_id` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port sqids-sequence-id` to check this endpoint against Python.

[sqids 0.5.2](https://pypi.org/project/sqids/0.5.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

整数列をSqidsで符号化。Python原版の `sqids.Sqids.encode` に対応します。既定アルファベット、ブロックリストとパディングなしで、非負の63ビット整数値を扱います。

ワークスペースのルートで起動

```sh
cargo run --locked -p sqids-sequence-id
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"numbers":[1,2,3]}' \
  http://127.0.0.1:8319/sequence-id
```

応答例

```json
"86Rf07"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `sqids_sequence_id::sequence_id` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port sqids-sequence-id` を付けると単体で検証できます。

[sqids 0.5.2](https://pypi.org/project/sqids/0.5.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

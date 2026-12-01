# shortuuid-compact-uuid

[English](#english) · [日本語](#日本語)

## English

Encode UUIDs in shortuuid's default alphabet. The reference is `shortuuid.encode`. Converts a canonical hyphenated UUID into a left-padded 22-character base-57 string.

From the workspace root

```sh
cargo run --locked -p shortuuid-compact-uuid
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"uuid":"00112233-4455-6677-8899-aabbccddeeff"}' \
  http://127.0.0.1:8318/compact-uuid
```

Example response

```json
"22ghH4zaK3XvUrCp48wnCb"
```

Use `BIND_ADDR` to set the listen address or call `shortuuid_compact_uuid::compact_uuid` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port shortuuid-compact-uuid` to check this endpoint against Python.

[shortuuid 1.0.13](https://pypi.org/project/shortuuid/1.0.13/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

UUIDを短縮表記に変換。Python原版の `shortuuid.encode` に対応します。標準のハイフン付きUUIDを既定の57進アルファベットで22文字にします。

ワークスペースのルートで起動

```sh
cargo run --locked -p shortuuid-compact-uuid
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"uuid":"00112233-4455-6677-8899-aabbccddeeff"}' \
  http://127.0.0.1:8318/compact-uuid
```

応答例

```json
"22ghH4zaK3XvUrCp48wnCb"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `shortuuid_compact_uuid::compact_uuid` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port shortuuid-compact-uuid` を付けると単体で検証できます。

[shortuuid 1.0.13](https://pypi.org/project/shortuuid/1.0.13/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

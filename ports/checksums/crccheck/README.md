# crccheck-checksum

[English](#english) · [日本語](#日本語)

## English

Compute CRC-16 and CRC-32 checksums. The reference is `crccheck.crc`. Selects MODBUS, XMODEM or CRC-32/ISO-HDLC for binary input.

From the workspace root

```sh
cargo run --locked -p crccheck-checksum
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"algorithm":"crc32","data":[49,50,51,52,53,54,55,56,57]}' \
  http://127.0.0.1:8261/checksum
```

Example response

```json
3421780262
```

Use `BIND_ADDR` to set the listen address or call `crccheck_checksum::checksum` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port crccheck-checksum` to check this endpoint against Python.

[crccheck 1.3.1](https://pypi.org/project/crccheck/1.3.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

CRC-16とCRC-32の検査値を計算。Python原版の `crccheck.crc` に対応します。バイト列に対してMODBUS・XMODEM・CRC-32/ISO-HDLCを選べます。

ワークスペースのルートで起動

```sh
cargo run --locked -p crccheck-checksum
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"algorithm":"crc32","data":[49,50,51,52,53,54,55,56,57]}' \
  http://127.0.0.1:8261/checksum
```

応答例

```json
3421780262
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `crccheck_checksum::checksum` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port crccheck-checksum` を付けると単体で検証できます。

[crccheck 1.3.1](https://pypi.org/project/crccheck/1.3.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

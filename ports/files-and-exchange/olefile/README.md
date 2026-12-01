# olefile-filetime

[English](#english) · [日本語](#日本語)

## English

Convert OLE FILETIME timestamps. The reference is `olefile.olefile.filetime2datetime`. Takes unsigned decimal 100-nanosecond ticks since 1601 and returns an ISO timestamp truncated to microseconds through year 9999.

From the workspace root

```sh
cargo run --locked -p olefile-filetime
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"ticks":"116444736001234569"}' \
  http://127.0.0.1:8375/filetime
```

Example response

```json
"1970-01-01T00:00:00.123456"
```

Use `BIND_ADDR` to set the listen address or call `olefile_filetime::filetime` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port olefile-filetime` to check this endpoint against Python.

[olefile 0.47](https://pypi.org/project/olefile/0.47/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

OLEのFILETIMEを日時に変換。Python原版の `olefile.olefile.filetime2datetime` に対応します。1601年以降の100ナノ秒単位の10進文字列から、マイクロ秒精度・9999年までのISO日時を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p olefile-filetime
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"ticks":"116444736001234569"}' \
  http://127.0.0.1:8375/filetime
```

応答例

```json
"1970-01-01T00:00:00.123456"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `olefile_filetime::filetime` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port olefile-filetime` を付けると単体で検証できます。

[olefile 0.47](https://pypi.org/project/olefile/0.47/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

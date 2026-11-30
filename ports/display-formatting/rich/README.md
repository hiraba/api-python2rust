# rich-filesize

[English](#english) · [日本語](#日本語)

## English

Format byte counts in decimal SI units. `rich.filesize.decimal` is the Python reference. Format a nonnegative u64 byte count. Set precision from 0 to 12 and optionally customize the separator. Values below 1000 retain the byte/bytes suffix.

From the workspace root

```sh
cargo run --locked -p rich-filesize
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"size":1250000,"precision":2}' \
  http://127.0.0.1:8043/decimal
```

Example response

```json
"1.25 MB"
```

Use `BIND_ADDR` to change the listener or call `rich_filesize::decimal` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port rich-filesize`.

[rich 15.0.0](https://pypi.org/project/rich/15.0.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

バイト数を十進SI単位で表示。`rich.filesize.decimal` を移植しました。非負のu64バイト数を表示用に変換します。precisionは0〜12、separatorで単位の前の区切りを指定できます。1000未満ではbyte・bytesを使います。

ワークスペースのルートから起動

```sh
cargo run --locked -p rich-filesize
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"size":1250000,"precision":2}' \
  http://127.0.0.1:8043/decimal
```

応答例

```json
"1.25 MB"
```

待受先は `BIND_ADDR` で変更できます。Rustからは `rich_filesize::decimal` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port rich-filesize` で選択できます。

[rich 15.0.0](https://pypi.org/project/rich/15.0.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)

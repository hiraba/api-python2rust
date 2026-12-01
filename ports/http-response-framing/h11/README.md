# h11-chunked-response

[English](#english) · [日本語](#日本語)

## English

Encode a chunked HTTP/1.1 response. The reference is `h11.Connection.send`. Serializes a status-200 reply to an HTTP/1.1 GET with ordered UTF-8 chunks and an empty trailer.

From the workspace root

```sh
cargo run --locked -p h11-chunked-response
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"chunks":["hello","猫"]}' \
  http://127.0.0.1:8244/chunked-response
```

Example response

```json
"HTTP/1.1 200 \r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n3\r\n猫\r\n0\r\n\r\n"
```

Use `BIND_ADDR` to set the listen address or call `h11_chunked_response::chunked_response` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port h11-chunked-response` to check this endpoint against Python.

[h11 0.16.0](https://pypi.org/project/h11/0.16.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

HTTP/1.1のチャンク応答を符号化。Python原版の `h11.Connection.send` に対応します。HTTP/1.1 GETへの200応答を生成し、UTF-8チャンクを指定順に符号化します。

ワークスペースのルートで起動

```sh
cargo run --locked -p h11-chunked-response
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"chunks":["hello","猫"]}' \
  http://127.0.0.1:8244/chunked-response
```

応答例

```json
"HTTP/1.1 200 \r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n3\r\n猫\r\n0\r\n\r\n"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `h11_chunked_response::chunked_response` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port h11-chunked-response` を付けると単体で検証できます。

[h11 0.16.0](https://pypi.org/project/h11/0.16.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

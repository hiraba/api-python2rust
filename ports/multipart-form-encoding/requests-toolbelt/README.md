# toolbelt-multipart

[English](#english) · [日本語](#日本語)

## English

Serialize multipart text fields. The reference is `requests_toolbelt.multipart.encoder.MultipartEncoder.to_string`. Builds a UTF-8 multipart body with an explicit ASCII alphanumeric boundary, ordered text fields and simple ASCII field names. Repeated names are preserved.

From the workspace root

```sh
cargo run --locked -p toolbelt-multipart
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"boundary":"Demo42","fields":[["title","日本語"],["tag","rust"]]}' \
  http://127.0.0.1:8208/multipart-body
```

Example response

```json
"--Demo42\r\nContent-Disposition: form-data; name=\"title\"\r\n\r\n日本語\r\n--Demo42\r\nContent-Disposition: form-data; name=\"tag\"\r\n\r\nrust\r\n--Demo42--\r\n"
```

Use `BIND_ADDR` to set the listen address or call `toolbelt_multipart::multipart_body` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port toolbelt-multipart` to check this endpoint against Python.

[requests-toolbelt 1.0.0](https://pypi.org/project/requests-toolbelt/1.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

マルチパートのフォーム項目をシリアライズ。Python原版の `requests_toolbelt.multipart.encoder.MultipartEncoder.to_string` に対応します。英数字の境界文字列、ASCIIの名前、UTF-8の値を使い、順番と重複名を保持したマルチパート本文を生成します。

ワークスペースのルートで起動

```sh
cargo run --locked -p toolbelt-multipart
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"boundary":"Demo42","fields":[["title","日本語"],["tag","rust"]]}' \
  http://127.0.0.1:8208/multipart-body
```

応答例

```json
"--Demo42\r\nContent-Disposition: form-data; name=\"title\"\r\n\r\n日本語\r\n--Demo42\r\nContent-Disposition: form-data; name=\"tag\"\r\n\r\nrust\r\n--Demo42--\r\n"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `toolbelt_multipart::multipart_body` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port toolbelt-multipart` を付けると単体で検証できます。

[requests-toolbelt 1.0.0](https://pypi.org/project/requests-toolbelt/1.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

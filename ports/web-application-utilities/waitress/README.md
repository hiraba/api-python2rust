# waitress-http-date

[English](#english) · [日本語](#日本語)

## English

Format HTTP dates. The reference is `waitress.utilities.build_http_date`. Formats whole Unix seconds from 1970 through year 9999 as an English GMT date.

From the workspace root

```sh
cargo run --locked -p waitress-http-date
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"seconds":946684800}' \
  http://127.0.0.1:8364/http-date
```

Example response

```json
"Sat, 01 Jan 2000 00:00:00 GMT"
```

Use `BIND_ADDR` to set the listen address or call `waitress_http_date::http_date` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port waitress-http-date` to check this endpoint against Python.

[waitress 3.0.2](https://pypi.org/project/waitress/3.0.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

HTTP日時を生成。Python原版の `waitress.utilities.build_http_date` に対応します。1970年から9999年までのUnix秒を英語のGMT日付に整形します。

ワークスペースのルートで起動

```sh
cargo run --locked -p waitress-http-date
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"seconds":946684800}' \
  http://127.0.0.1:8364/http-date
```

応答例

```json
"Sat, 01 Jan 2000 00:00:00 GMT"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `waitress_http_date::http_date` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port waitress-http-date` を付けると単体で検証できます。

[waitress 3.0.2](https://pypi.org/project/waitress/3.0.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

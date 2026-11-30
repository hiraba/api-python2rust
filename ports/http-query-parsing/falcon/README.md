# falcon-query

[English](#english) · [日本語](#日本語)

## English

Decode query fields and comma-separated values. The reference is `falcon.uri.parse_query_string`. Preserves repeated values and distinguishes literal commas from %2C. Options control blank values and CSV splitting. UTF-8 percent decoding uses replacement characters on malformed bytes.

From the workspace root

```sh
cargo run --locked -p falcon-query
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"query":"tag=a%2Cb,c&tag=%E8%8C%B6&empty=","keep_blank":false,"csv":true}' \
  http://127.0.0.1:8127/parse-query
```

Example response

```json
{"tag":["a,b","c","茶"]}
```

Use `BIND_ADDR` to set the listen address or call `falcon_query::parse_query` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port falcon-query` to check this endpoint against Python.

[falcon 4.4.0](https://pypi.org/project/falcon/4.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

クエリ項目とカンマ区切りの値を復号。Python原版の `falcon.uri.parse_query_string` に対応します。重複した値を保持し、生のカンマと%2Cを区別します。空値の保持とCSV分割を切り替えられます。不正なUTF-8バイトは置換文字に変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p falcon-query
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"query":"tag=a%2Cb,c&tag=%E8%8C%B6&empty=","keep_blank":false,"csv":true}' \
  http://127.0.0.1:8127/parse-query
```

応答例

```json
{"tag":["a,b","c","茶"]}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `falcon_query::parse_query` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port falcon-query` を付けると単体で検証できます。

[falcon 4.4.0](https://pypi.org/project/falcon/4.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

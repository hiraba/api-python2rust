# jsonlines-read

[English](#english) · [日本語](#日本語)

## English

Read newline-delimited JSON records. The reference is `jsonlines.Reader.iter`. Returns JSON values from LF or CRLF records. Options allow null records or skip invalid lines. Numbers must be representable by serde_json.

From the workspace root

```sh
cargo run --locked -p jsonlines-read
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"{\"id\":1}\n{\"id\":2}\n","allow_null":false,"skip_invalid":false}' \
  http://127.0.0.1:8179/read-records
```

Example response

```json
[{"id":1},{"id":2}]
```

Use `BIND_ADDR` to set the listen address or call `jsonlines_read::read_records` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port jsonlines-read` to check this endpoint against Python.

[jsonlines 4.0.0](https://pypi.org/project/jsonlines/4.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

改行区切りのJSONレコードを読み取る。Python原版の `jsonlines.Reader.iter` に対応します。LF・CRLF区切りのJSON値を返します。nullの許可と不正行のスキップを指定できます。数値はserde_jsonの表現範囲が対象です。

ワークスペースのルートで起動

```sh
cargo run --locked -p jsonlines-read
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"{\"id\":1}\n{\"id\":2}\n","allow_null":false,"skip_invalid":false}' \
  http://127.0.0.1:8179/read-records
```

応答例

```json
[{"id":1},{"id":2}]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `jsonlines_read::read_records` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port jsonlines-read` を付けると単体で検証できます。

[jsonlines 4.0.0](https://pypi.org/project/jsonlines/4.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

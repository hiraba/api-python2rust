# dotenv-expand

[English](#english) · [日本語](#日本語)

## English

Expand dotenv placeholders using a supplied mapping. The reference is `dotenv.variables.parse_variables`. Resolves braced variables and :- defaults in one pass against the supplied mapping. The result is limited to 2 MiB.

From the workspace root

```sh
cargo run --locked -p dotenv-expand
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"template":"${HOST:-localhost}:${PORT}","variables":{"PORT":"8000"}}' \
  http://127.0.0.1:8081/expand
```

Example response

```json
"localhost:8000"
```

Use `BIND_ADDR` to set the listen address or call `dotenv_expand::expand` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port dotenv-expand` to check this endpoint against Python.

[python-dotenv 1.2.4](https://pypi.org/project/python-dotenv/1.2.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

指定した変数でdotenvのプレースホルダーを展開。Python原版の `dotenv.variables.parse_variables` に対応します。指定された変数マップに対して波括弧の変数と :- の既定値を1回展開します。結果は最大2 MiBです。

ワークスペースのルートで起動

```sh
cargo run --locked -p dotenv-expand
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"template":"${HOST:-localhost}:${PORT}","variables":{"PORT":"8000"}}' \
  http://127.0.0.1:8081/expand
```

応答例

```json
"localhost:8000"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `dotenv_expand::expand` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port dotenv-expand` を付けると単体で検証できます。

[python-dotenv 1.2.4](https://pypi.org/project/python-dotenv/1.2.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# starlette-routes

[English](#english) · [日本語](#日本語)

## English

Match typed route templates against paths. `starlette.routing.compile_path` is the Python reference. Use absolute path templates with literal segments and str, int, float, uuid or path converters. Results are a parameter object or JSON null on a mismatch. Integers must fit u64, floats must be finite, and templates are limited to 4096 bytes.

From the workspace root

```sh
cargo run --locked -p starlette-routes
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"template":"/books/{id:int}","path":"/books/42"}' \
  http://127.0.0.1:8030/match-path
```

Example response

```json
{"id":42}
```

Use `BIND_ADDR` to change the listener or call `starlette_routes::match_path` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port starlette-routes`.

[starlette 1.10.0](https://pypi.org/project/starlette/1.10.0/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

型付きルートとパスの照合。`starlette.routing.compile_path` を移植しました。絶対パスのテンプレートとstr・int・float・uuid・pathコンバーターが対象です。一致時は引数オブジェクト、不一致時はnullを返します。整数はu64、浮動小数は有限値、テンプレートは4096バイトまでです。

ワークスペースのルートから起動

```sh
cargo run --locked -p starlette-routes
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"template":"/books/{id:int}","path":"/books/42"}' \
  http://127.0.0.1:8030/match-path
```

応答例

```json
{"id":42}
```

待受先は `BIND_ADDR` で変更できます。Rustからは `starlette_routes::match_path` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port starlette-routes` で選択できます。

[starlette 1.10.0](https://pypi.org/project/starlette/1.10.0/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)

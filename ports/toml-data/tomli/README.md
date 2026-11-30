# tomli-read

[English](#english) · [日本語](#日本語)

## English

Decode TOML tables, arrays and scalar values. `tomli.loads` is the Python reference. Parse common TOML 1.0 tables, arrays, quoted strings, finite numbers, booleans and timestamps. Date/time values use TOML timestamp strings in the JSON response. Integers fit i64. Invalid input returns 422.

From the workspace root

```sh
cargo run --locked -p tomli-read
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"[app]\nports = [8000, 8001]"}' \
  http://127.0.0.1:8038/loads
```

Example response

```json
{"app":{"ports":[8000,8001]}}
```

Use `BIND_ADDR` to change the listener or call `tomli_read::loads` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port tomli-read`.

[tomli 2.5.0](https://pypi.org/project/tomli/2.5.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

TOMLのテーブル・配列・スカラーを読み込み。`tomli.loads` を移植しました。TOML 1.0のテーブル、配列、引用符付き文字列、有限数値、真偽値、日時を読み込みます。日時はTOML形式の文字列、整数はi64としてJSONに変換します。不正な入力には422を返します。

ワークスペースのルートから起動

```sh
cargo run --locked -p tomli-read
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"[app]\nports = [8000, 8001]"}' \
  http://127.0.0.1:8038/loads
```

応答例

```json
{"app":{"ports":[8000,8001]}}
```

待受先は `BIND_ADDR` で変更できます。Rustからは `tomli_read::loads` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port tomli-read` で選択できます。

[tomli 2.5.0](https://pypi.org/project/tomli/2.5.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)

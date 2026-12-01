# pydash-group

[English](#english) · [日本語](#日本語)

## English

Group records by a string field. The reference is `pydash.group_by`. Groups flat or nested JSON records by a single top-level string field and preserves input order within each group.

From the workspace root

```sh
cargo run --locked -p pydash-group
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"records":[{"team":"A","id":1},{"team":"B","id":2},{"team":"A","id":3}],"field":"team"}' \
  http://127.0.0.1:8231/group-records
```

Example response

```json
{"A":[{"team":"A","id":1},{"team":"A","id":3}],"B":[{"team":"B","id":2}]}
```

Use `BIND_ADDR` to set the listen address or call `pydash_group::group_records` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port pydash-group` to check this endpoint against Python.

[pydash 8.1.0](https://pypi.org/project/pydash/8.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

文字列フィールドごとにレコードを分類。Python原版の `pydash.group_by` に対応します。各レコードのトップレベルの文字列フィールドをキーとして分類し、グループ内の入力順を保ちます。

ワークスペースのルートで起動

```sh
cargo run --locked -p pydash-group
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"records":[{"team":"A","id":1},{"team":"B","id":2},{"team":"A","id":3}],"field":"team"}' \
  http://127.0.0.1:8231/group-records
```

応答例

```json
{"A":[{"team":"A","id":1},{"team":"A","id":3}],"B":[{"team":"B","id":2}]}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pydash_group::group_records` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port pydash-group` を付けると単体で検証できます。

[pydash 8.1.0](https://pypi.org/project/pydash/8.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

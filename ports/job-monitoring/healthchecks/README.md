# healthchecks-list

[English](#english) · [日本語](#日本語)

## English

Set `CHECKS_READ_KEY` to a 32-character ASCII key before starting. Use the same value in the `X-Api-Key` request header. The API serves one project. Repeated `tag` parameters match all supplied tags as whole words; `slug` matches exactly.

Set `CHECKS_FILE` to the JSON object returned by the upstream v1 list endpoint using a **read-only** key (`{"checks":[...]}`). Each entry needs `name`, `slug`, `tags` and `unique_key`. The response allows only upstream read-only fields. Missing or incorrect keys return 401. Two synthetic checks are included for local use. Status and timestamps reflect the export time; refresh the file and restart to update them. Ping ingestion, scheduling and alerts run in upstream Healthchecks.

Start the server

```sh
export CHECKS_READ_KEY="example-readonly-key-12345678901"
cargo run --locked -p healthchecks-list
```

In a second terminal

```sh
export CHECKS_READ_KEY="example-readonly-key-12345678901"
curl 'http://127.0.0.1:8007/api/v1/checks/?tag=ops' -H "X-Api-Key: $CHECKS_READ_KEY"
```

Set `BIND_ADDR` to change the default address, `127.0.0.1:8007`. Run the live Python comparison from the repository root.

```sh
sh tests/run_catalog_comparison.sh healthchecks
```

[healthchecks/healthchecks](https://github.com/healthchecks/healthchecks/blob/9fc1695a25d2dfca8ae6b2f1948f297c3b26e1ac/hc/api/tests/test_list_checks.py) · [BSD-3-Clause](LICENSE)

## 日本語

起動前に `CHECKS_READ_KEY` に32文字のASCIIキーを設定し、リクエストの `X-Api-Key` に同じ値を指定します。対象は1プロジェクトです。`tag` は完全一致で、複数指定すると全タグを含む項目を返します。`slug` は完全一致です。

`CHECKS_FILE` は原版v1の一覧を**読み取り専用キー**で取得したJSON（`{"checks":[...]}`）です。各項目には `name`、`slug`、`tags`、`unique_key` が必要です。応答に含めるフィールドは原版の読み取り専用項目に限定しています。キーがない場合や一致しない場合は401です。サンプルは架空の2件です。状態や時刻はエクスポート時点の値です。更新にはファイルの差し替えと再起動が必要です。ping受信、スケジュール管理、通知は原版側が担当します。

サーバーの起動

```sh
export CHECKS_READ_KEY="example-readonly-key-12345678901"
cargo run --locked -p healthchecks-list
```

別のターミナルから実行

```sh
export CHECKS_READ_KEY="example-readonly-key-12345678901"
curl 'http://127.0.0.1:8007/api/v1/checks/?tag=ops' -H "X-Api-Key: $CHECKS_READ_KEY"
```

既定の待受先は `127.0.0.1:8007` です。`BIND_ADDR` で変更できます。原版との比較はリポジトリのルートから実行します。

```sh
sh tests/run_catalog_comparison.sh healthchecks
```

[healthchecks/healthchecks](https://github.com/healthchecks/healthchecks/blob/9fc1695a25d2dfca8ae6b2f1948f297c3b26e1ac/hc/api/tests/test_list_checks.py) · [BSD-3-Clause](LICENSE)

# flask-config

[English](#english) · [日本語](#日本語)

## English

Nested configuration from supplied environment strings. `flask.Config.from_prefixed_env` is the Python reference. Supply a map of environment variable names to strings. The default prefix is `FLASK_`; `prefix` replaces its name. Values are decoded as JSON when possible. Double underscores select nested objects, up to 64 levels. `initial` optionally supplies the starting object. The process environment is never consulted.

From the workspace root

```sh
cargo run --locked -p flask-config
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"variables":{"FLASK_DB__PORT":"5432","FLASK_DEBUG":"true","IGNORED":"a"}}' \
  http://127.0.0.1:8025/from-prefixed-env
```

Example response

```json
{"DB":{"PORT":5432},"DEBUG":true}
```

Use `BIND_ADDR` to change the listener or call `flask_config::from_prefixed_env` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port flask-config`.

[Flask 3.1.3](https://pypi.org/project/Flask/3.1.3/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

指定した環境変数から入れ子の設定を生成。`flask.Config.from_prefixed_env` を移植しました。`variables` に変数名と文字列値を渡します。既定の接頭辞は `FLASK_` で、`prefix` で変更できます。値は可能ならJSONとして読み込み、二重アンダースコアで最大64階層のオブジェクトを指定します。`initial` は初期値です。入力には呼び出し側の渡した辞書だけを使います。

ワークスペースのルートから起動

```sh
cargo run --locked -p flask-config
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"variables":{"FLASK_DB__PORT":"5432","FLASK_DEBUG":"true","IGNORED":"a"}}' \
  http://127.0.0.1:8025/from-prefixed-env
```

応答例

```json
{"DB":{"PORT":5432},"DEBUG":true}
```

待受先は `BIND_ADDR` で変更できます。Rustからは `flask_config::from_prefixed_env` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port flask-config` で選択できます。

[Flask 3.1.3](https://pypi.org/project/Flask/3.1.3/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)

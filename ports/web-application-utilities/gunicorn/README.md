# gunicorn-bind-address

[English](#english) · [日本語](#日本語)

## English

Parse Gunicorn TCP bind addresses. The reference is `gunicorn.util.parse_address`. Supports hostnames, bracketed IPv6, optional tcp:// and a default port. An empty address selects 0.0.0.0.

From the workspace root

```sh
cargo run --locked -p gunicorn-bind-address
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"address":"tcp://[::1]:9200","default_port":8000}' \
  http://127.0.0.1:8365/bind-address
```

Example response

```json
["::1",9200]
```

Use `BIND_ADDR` to set the listen address or call `gunicorn_bind_address::bind_address` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port gunicorn-bind-address` to check this endpoint against Python.

[gunicorn 27.0.1](https://pypi.org/project/gunicorn/27.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

GunicornのTCP待受アドレスを解析。Python原版の `gunicorn.util.parse_address` に対応します。ホスト名、角括弧付きIPv6、tcp://、既定ポートを扱い、空のアドレスは0.0.0.0にします。

ワークスペースのルートで起動

```sh
cargo run --locked -p gunicorn-bind-address
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"address":"tcp://[::1]:9200","default_port":8000}' \
  http://127.0.0.1:8365/bind-address
```

応答例

```json
["::1",9200]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `gunicorn_bind_address::bind_address` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port gunicorn-bind-address` を付けると単体で検証できます。

[gunicorn 27.0.1](https://pypi.org/project/gunicorn/27.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

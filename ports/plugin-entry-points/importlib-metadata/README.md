# entrypoint-components

[English](#english) · [日本語](#日本語)

## English

Split a Python entry point into its components. The reference is `importlib_metadata.EntryPoint.module, attr and extras`. Accepts dotted ASCII identifiers and optional comma-separated alphanumeric extras.

From the workspace root

```sh
cargo run --locked -p entrypoint-components
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"demo.main:App.run [web, cli]"}' \
  http://127.0.0.1:8235/components
```

Example response

```json
["demo.main","App.run",["web","cli"]]
```

Use `BIND_ADDR` to set the listen address or call `entrypoint_components::components` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port entrypoint-components` to check this endpoint against Python.

[importlib-metadata 10.2.0](https://pypi.org/project/importlib-metadata/10.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Pythonのエントリーポイントを構成要素に分解。Python原版の `importlib_metadata.EntryPoint.module, attr and extras` に対応します。ドット区切りのASCII識別子と、カンマ区切りの英数字のextrasを受け付けます。

ワークスペースのルートで起動

```sh
cargo run --locked -p entrypoint-components
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"demo.main:App.run [web, cli]"}' \
  http://127.0.0.1:8235/components
```

応答例

```json
["demo.main","App.run",["web","cli"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `entrypoint_components::components` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port entrypoint-components` を付けると単体で検証できます。

[importlib-metadata 10.2.0](https://pypi.org/project/importlib-metadata/10.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

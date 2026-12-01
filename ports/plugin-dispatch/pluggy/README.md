# pluggy-hook-order

[English](#english) · [日本語](#日本語)

## English

Order synchronous plugin hook calls. The reference is `pluggy.PluginManager.hook`. Accepts unique plugin names in registration order with tryfirst, normal or trylast priority and returns the synchronous non-wrapper invocation order.

From the workspace root

```sh
cargo run --locked -p pluggy-hook-order
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"plugins":[["base","normal"],["trace","tryfirst"],["audit","trylast"]]}' \
  http://127.0.0.1:8175/hook-order
```

Example response

```json
["trace","base","audit"]
```

Use `BIND_ADDR` to set the listen address or call `pluggy_hook_order::hook_order` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port pluggy-hook-order` to check this endpoint against Python.

[pluggy 1.7.0](https://pypi.org/project/pluggy/1.7.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

同期プラグインフックの呼び出し順を決定。Python原版の `pluggy.PluginManager.hook` に対応します。登録順に指定された重複しない名前と優先度から、ラッパーを使わない同期フックの実行順を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pluggy-hook-order
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"plugins":[["base","normal"],["trace","tryfirst"],["audit","trylast"]]}' \
  http://127.0.0.1:8175/hook-order
```

応答例

```json
["trace","base","audit"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pluggy_hook_order::hook_order` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port pluggy-hook-order` を付けると単体で検証できます。

[pluggy 1.7.0](https://pypi.org/project/pluggy/1.7.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

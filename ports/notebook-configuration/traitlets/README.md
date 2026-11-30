# traitlets-config

[English](#english) · [日本語](#日本語)

## English

Merge nested configuration sections. The reference is `traitlets.config.Config.merge`. Class sections use capitalized ASCII keys and must contain objects. Ordinary options, including dictionary-valued options, are replaced as units. Use ASCII letter or underscore initial keys.

From the workspace root

```sh
cargo run --locked -p traitlets-config
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"base":{"App":{"flags":{"a":1},"level":1}},"overlay":{"App":{"flags":{"b":2}}}}' \
  http://127.0.0.1:8118/merge-config
```

Example response

```json
{"App":{"flags":{"b":2},"level":1}}
```

Use `BIND_ADDR` to set the listen address or call `traitlets_config::merge_config` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port traitlets-config` to check this endpoint against Python.

[traitlets 5.16.1](https://pypi.org/project/traitlets/5.16.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

設定セクションを再帰的に上書き。Python原版の `traitlets.config.Config.merge` に対応します。ASCII大文字で始まるクラスセクションの値はオブジェクトです。通常のオプションは辞書も含めて丸ごと置き換えます。キーの先頭にはASCII英字または下線を使用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p traitlets-config
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"base":{"App":{"flags":{"a":1},"level":1}},"overlay":{"App":{"flags":{"b":2}}}}' \
  http://127.0.0.1:8118/merge-config
```

応答例

```json
{"App":{"flags":{"b":2},"level":1}}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `traitlets_config::merge_config` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port traitlets-config` を付けると単体で検証できます。

[traitlets 5.16.1](https://pypi.org/project/traitlets/5.16.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

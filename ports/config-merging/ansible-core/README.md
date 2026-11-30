# ansible-merge

[English](#english) · [日本語](#日本語)

## English

Recursively merge configuration dictionaries. The reference is `ansible.utils.vars.merge_hash`. Supports recursive object merging and all six list_merge policies for lists of strings. Conflicting scalar values take the right-hand value.

From the workspace root

```sh
cargo run --locked -p ansible-merge
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"base":{"app":{"flags":["old","shared"],"workers":2}},"overlay":{"app":{"flags":["shared","new"]}},"policy":"append_rp"}' \
  http://127.0.0.1:8105/merge
```

Example response

```json
{"app":{"flags":["old","shared","new"],"workers":2}}
```

Use `BIND_ADDR` to set the listen address or call `ansible_merge::merge` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port ansible-merge` to check this endpoint against Python.

[ansible-core 2.21.6](https://pypi.org/project/ansible-core/2.21.6/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

設定辞書を再帰的にマージ。Python原版の `ansible.utils.vars.merge_hash` に対応します。オブジェクトを再帰的に統合し、文字列リストには6種類のlist_mergeを適用できます。スカラー値の競合では右側を採用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p ansible-merge
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"base":{"app":{"flags":["old","shared"],"workers":2}},"overlay":{"app":{"flags":["shared","new"]}},"policy":"append_rp"}' \
  http://127.0.0.1:8105/merge
```

応答例

```json
{"app":{"flags":["old","shared","new"],"workers":2}}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `ansible_merge::merge` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port ansible-merge` を付けると単体で検証できます。

[ansible-core 2.21.6](https://pypi.org/project/ansible-core/2.21.6/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

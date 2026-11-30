# jsonpatch-apply

[English](#english) · [日本語](#日本語)

## English

Apply RFC 6902 operations to a JSON document. `jsonpatch.apply_patch` is the Python reference. Apply add, remove, replace, move, copy and test to a private copy. Failed operations return 422. Accepts at most 128 operations; each intermediate JSON document is limited to 1 MiB.

From the workspace root

```sh
cargo run --locked -p jsonpatch-apply
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"document":{"tags":["a"]},"patch":[{"op":"add","path":"/tags/-","value":"b"}]}' \
  http://127.0.0.1:8037/apply-patch
```

Example response

```json
{"tags":["a","b"]}
```

Use `BIND_ADDR` to change the listener or call `jsonpatch_apply::apply_patch` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port jsonpatch-apply`.

[jsonpatch 1.48](https://pypi.org/project/jsonpatch/1.48/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

RFC 6902の操作列をJSON文書に適用。`jsonpatch.apply_patch` を移植しました。add・remove・replace・move・copy・testを文書のコピーに順番に適用します。失敗時は422です。最大128操作、各中間文書はJSONで1 MiBまでです。

ワークスペースのルートから起動

```sh
cargo run --locked -p jsonpatch-apply
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"document":{"tags":["a"]},"patch":[{"op":"add","path":"/tags/-","value":"b"}]}' \
  http://127.0.0.1:8037/apply-patch
```

応答例

```json
{"tags":["a","b"]}
```

待受先は `BIND_ADDR` で変更できます。Rustからは `jsonpatch_apply::apply_patch` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port jsonpatch-apply` で選択できます。

[jsonpatch 1.48](https://pypi.org/project/jsonpatch/1.48/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)

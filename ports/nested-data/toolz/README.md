# toolz-assoc

[English](#english) · [日本語](#日本語)

## English

Update nested mappings without changing the input. `toolz.dicttoolz.assoc_in` is the Python reference. Use one to 64 string keys to set a value in a copy of a JSON object. Missing intermediate objects are created. Existing intermediate values must be objects.

From the workspace root

```sh
cargo run --locked -p toolz-assoc
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"mapping":{"user":{"id":3}},"keys":["user","name"],"value":"Ada"}' \
  http://127.0.0.1:8049/assoc-in
```

Example response

```json
{"user":{"id":3,"name":"Ada"}}
```

Use `BIND_ADDR` to change the listener or call `toolz_assoc::assoc_in` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port toolz-assoc`.

[toolz 1.2.0](https://pypi.org/project/toolz/1.2.0/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

元の辞書を保持して入れ子の値を更新。`toolz.dicttoolz.assoc_in` を移植しました。1〜64個の文字列キーでJSONオブジェクトのコピーに値を設定します。途中のオブジェクトが存在しない場合は作成し、既存の中間値がオブジェクト以外なら422です。

ワークスペースのルートから起動

```sh
cargo run --locked -p toolz-assoc
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"mapping":{"user":{"id":3}},"keys":["user","name"],"value":"Ada"}' \
  http://127.0.0.1:8049/assoc-in
```

応答例

```json
{"user":{"id":3,"name":"Ada"}}
```

待受先は `BIND_ADDR` で変更できます。Rustからは `toolz_assoc::assoc_in` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port toolz-assoc` で選択できます。

[toolz 1.2.0](https://pypi.org/project/toolz/1.2.0/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)

# babel-lists

[English](#english) · [日本語](#日本語)

## English

Format standard lists in four locales. `babel.lists.format_list` is the Python reference. Use the standard list style with locale en, fr, de or ja and an array of strings. The formatter handles empty, singleton, pair and longer lists.

From the workspace root

```sh
cargo run --locked -p babel-lists
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"locale":"en","items":["tea","coffee","water"]}' \
  http://127.0.0.1:8044/format-list
```

Example response

```json
"tea, coffee, and water"
```

Use `BIND_ADDR` to change the listener or call `babel_lists::format_list` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port babel-lists`.

[Babel 2.19.0](https://pypi.org/project/Babel/2.19.0/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

4言語の規則で語句の一覧を整形。`babel.lists.format_list` を移植しました。標準のリスト書式に対応します。en・fr・de・jaのいずれかと文字列配列を渡し、空・1件・2件・3件以上を各言語に合わせて整形します。

ワークスペースのルートから起動

```sh
cargo run --locked -p babel-lists
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"locale":"en","items":["tea","coffee","water"]}' \
  http://127.0.0.1:8044/format-list
```

応答例

```json
"tea, coffee, and water"
```

待受先は `BIND_ADDR` で変更できます。Rustからは `babel_lists::format_list` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port babel-lists` で選択できます。

[Babel 2.19.0](https://pypi.org/project/Babel/2.19.0/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)

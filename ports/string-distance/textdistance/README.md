# textdistance-edit

[English](#english) · [日本語](#日本語)

## English

Compute Unicode edit and padded Hamming distances. `textdistance.levenshtein / hamming` is the Python reference. Distance is computed over Unicode scalar values. Hamming counts unequal and unmatched characters. Levenshtein uses unit insertion, deletion and substitution costs and at most four million character pairs.

From the workspace root

```sh
cargo run --locked -p textdistance-edit
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"metric":"levenshtein","a":"kitten","b":"sitting"}' \
  http://127.0.0.1:8047/distance
```

Example response

```json
3
```

Use `BIND_ADDR` to change the listener or call `textdistance_edit::distance` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port textdistance-edit`.

[textdistance 4.6.3](https://pypi.org/project/textdistance/4.6.3/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

Unicode文字列の編集距離・ハミング距離を計算。`textdistance.levenshtein / hamming` を移植しました。Unicodeスカラー値を単位に処理します。ハミング距離では末尾の余った文字も数えます。編集距離は挿入・削除・置換が各1で、比較は最大400万文字ペアです。

ワークスペースのルートから起動

```sh
cargo run --locked -p textdistance-edit
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"metric":"levenshtein","a":"kitten","b":"sitting"}' \
  http://127.0.0.1:8047/distance
```

応答例

```json
3
```

待受先は `BIND_ADDR` で変更できます。Rustからは `textdistance_edit::distance` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port textdistance-edit` で選択できます。

[textdistance 4.6.3](https://pypi.org/project/textdistance/4.6.3/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)

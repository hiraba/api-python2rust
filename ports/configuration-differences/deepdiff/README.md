# deepdiff-string-map

[English](#english) · [日本語](#日本語)

## English

Compare string-valued configuration maps. The reference is `deepdiff.DeepDiff`. Emits DeepDiff verbose-level-2 additions, removals and value changes. Supports single-line string values and keys made of ASCII letters, digits, spaces, dashes and underscores. When fewer than 33% of keys overlap and the union contains multiple keys, the result reports a replacement at the root.

From the workspace root

```sh
cargo run --locked -p deepdiff-string-map
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"before":{"mode":"dev","region":"jp"},"after":{"mode":"prod","lang":"ja"}}' \
  http://127.0.0.1:8174/map-diff
```

Example response

```json
{"dictionary_item_added":{"root['lang']":"ja"},"dictionary_item_removed":{"root['region']":"jp"},"values_changed":{"root['mode']":{"new_value":"prod","old_value":"dev"}}}
```

Use `BIND_ADDR` to set the listen address or call `deepdiff_string_map::map_diff` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port deepdiff-string-map` to check this endpoint against Python.

[deepdiff 9.2.1](https://pypi.org/project/deepdiff/9.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

文字列設定マップの変更点を抽出。Python原版の `deepdiff.DeepDiff` に対応します。文字列の追加・削除・変更をverbose_level=2の形式で返します。値は1行、キーはASCII英数字・空白・ハイフン・アンダースコアに対応します。両方のマップを合わせてキーが複数あり、共通キーの割合が33%未満の場合はルート全体の変更を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p deepdiff-string-map
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"before":{"mode":"dev","region":"jp"},"after":{"mode":"prod","lang":"ja"}}' \
  http://127.0.0.1:8174/map-diff
```

応答例

```json
{"dictionary_item_added":{"root['lang']":"ja"},"dictionary_item_removed":{"root['region']":"jp"},"values_changed":{"root['mode']":{"new_value":"prod","old_value":"dev"}}}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `deepdiff_string_map::map_diff` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port deepdiff-string-map` を付けると単体で検証できます。

[deepdiff 9.2.1](https://pypi.org/project/deepdiff/9.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# treelib-leaf-paths

[English](#english) · [日本語](#日本語)

## English

Enumerate paths from a tree root to its leaves. The reference is `treelib.Tree.paths_to_leaves`. Accepts (identifier, parent) pairs in insertion order, with a null parent for the root. Preserves leaf insertion order. Supports up to 2048 nodes. Across the returned paths, the combined UTF-8 identifier lengths plus four bytes per occurrence must fit within four million bytes.

From the workspace root

```sh
cargo run --locked -p treelib-leaf-paths
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"nodes":[["root",null],["a","root"],["b","root"],["c","a"]]}' \
  http://127.0.0.1:8217/leaf-paths
```

Example response

```json
[["root","b"],["root","a","c"]]
```

Use `BIND_ADDR` to set the listen address or call `treelib_leaf_paths::leaf_paths` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port treelib-leaf-paths` to check this endpoint against Python.

[treelib 1.8.0](https://pypi.org/project/treelib/1.8.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

木の根から各葉までの経路を列挙。Python原版の `treelib.Tree.paths_to_leaves` に対応します。識別子・親の組を挿入順に指定し、根の親はnullにします。葉の挿入順に経路を返します。最大2048ノードです。全経路中に現れる各識別子のUTF-8バイト数に4を加えた合計は400万までです。

ワークスペースのルートで起動

```sh
cargo run --locked -p treelib-leaf-paths
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"nodes":[["root",null],["a","root"],["b","root"],["c","a"]]}' \
  http://127.0.0.1:8217/leaf-paths
```

応答例

```json
[["root","b"],["root","a","c"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `treelib_leaf_paths::leaf_paths` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port treelib-leaf-paths` を付けると単体で検証できます。

[treelib 1.8.0](https://pypi.org/project/treelib/1.8.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

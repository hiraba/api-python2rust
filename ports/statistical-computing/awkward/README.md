# awkward-flatten-lists

[English](#english) · [日本語](#日本語)

## English

Flatten ragged integer lists. The reference is `awkward.flatten`. Flattens axis 1, dropping missing lists and retaining missing elements inside present lists.

From the workspace root

```sh
cargo run --locked -p awkward-flatten-lists
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rows":[[1,null],null,[],[2,3]]}' \
  http://127.0.0.1:8341/flatten-lists
```

Example response

```json
[1,null,2,3]
```

Use `BIND_ADDR` to set the listen address or call `awkward_flatten_lists::flatten_lists` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port awkward-flatten-lists` to check this endpoint against Python.

[awkward 2.15.1](https://pypi.org/project/awkward/2.15.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

不揃いの整数リストを平坦化。Python原版の `awkward.flatten` に対応します。軸1を展開し、欠損したリストは除き、リスト内部の欠損要素は保持します。

ワークスペースのルートで起動

```sh
cargo run --locked -p awkward-flatten-lists
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rows":[[1,null],null,[],[2,3]]}' \
  http://127.0.0.1:8341/flatten-lists
```

応答例

```json
[1,null,2,3]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `awkward_flatten_lists::flatten_lists` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port awkward-flatten-lists` を付けると単体で検証できます。

[awkward 2.15.1](https://pypi.org/project/awkward/2.15.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

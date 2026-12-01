# botocore-tree-hash

[English](#english) · [日本語](#日本語)

## English

Calculate an AWS Glacier SHA-256 tree hash. The reference is `botocore.utils.calculate_tree_hash`. Concatenates UTF-8 segments, hashes 1 MiB leaves and combines sibling digests. Supports up to 8 MiB of text.

From the workspace root

```sh
cargo run --locked -p botocore-tree-hash
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"segments":["one","two"]}' \
  http://127.0.0.1:8250/tree-hash
```

Example response

```json
"25b6746d5172ed6352966a013d93ac846e1110d5a25e8f183b5931f4688842a1"
```

Use `BIND_ADDR` to set the listen address or call `botocore_tree_hash::tree_hash` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port botocore-tree-hash` to check this endpoint against Python.

[botocore 1.44.16](https://pypi.org/project/botocore/1.44.16/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

AWS Glacier形式のSHA-256ツリーハッシュを計算。Python原版の `botocore.utils.calculate_tree_hash` に対応します。UTF-8断片を結合し、1 MiB単位の葉と兄弟ダイジェストからハッシュを求めます。最大8 MiBです。

ワークスペースのルートで起動

```sh
cargo run --locked -p botocore-tree-hash
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"segments":["one","two"]}' \
  http://127.0.0.1:8250/tree-hash
```

応答例

```json
"25b6746d5172ed6352966a013d93ac846e1110d5a25e8f183b5931f4688842a1"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `botocore_tree_hash::tree_hash` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port botocore-tree-hash` を付けると単体で検証できます。

[botocore 1.44.16](https://pypi.org/project/botocore/1.44.16/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

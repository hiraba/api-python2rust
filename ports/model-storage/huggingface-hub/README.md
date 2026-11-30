# hf-weight-shards

[English](#english) · [日本語](#日本語)

## English

Plan model-weight shards from ordered tensor sizes. The reference is `huggingface_hub.split_state_dict_into_shards_factory`. Supply distinct tensor names and byte sizes without shared storage. Returns the names inside each shard in reference file order, including standalone oversized tensors.

From the workspace root

```sh
cargo run --locked -p hf-weight-shards
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"tensors":[["a",4],["b",9],["c",3]],"limit":8}' \
  http://127.0.0.1:8085/plan-shards
```

Example response

```json
[["b"],["a","c"]]
```

Use `BIND_ADDR` to set the listen address or call `hf_weight_shards::plan_shards` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port hf-weight-shards` to check this endpoint against Python.

[huggingface-hub 0.36.0](https://pypi.org/project/huggingface-hub/0.36.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

順序付きテンソルサイズからモデルの分割を計画。Python原版の `huggingface_hub.split_state_dict_into_shards_factory` に対応します。ストレージを共有しないテンソルの一意な名前とバイト数を指定します。上限を超える単独テンソルも含め、原版のファイル順に各シャードの名前一覧を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p hf-weight-shards
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"tensors":[["a",4],["b",9],["c",3]],"limit":8}' \
  http://127.0.0.1:8085/plan-shards
```

応答例

```json
[["b"],["a","c"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `hf_weight_shards::plan_shards` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port hf-weight-shards` を付けると単体で検証できます。

[huggingface-hub 0.36.0](https://pypi.org/project/huggingface-hub/0.36.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# datasets-shard

[English](#english) · [日本語](#日本語)

## English

Select contiguous or interleaved dataset rows. The reference is `datasets.Dataset.shard`. Selects one shard from a JSON row array by zero-based index. Supply between one and the number of rows for the shard count.

From the workspace root

```sh
cargo run --locked -p datasets-shard
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rows":[0,1,2,3,4,5,6],"count":3,"index":1,"contiguous":true}' \
  http://127.0.0.1:8086/shard
```

Example response

```json
[3,4]
```

Use `BIND_ADDR` to set the listen address or call `datasets_shard::shard` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port datasets-shard` to check this endpoint against Python.

[datasets 3.6.0](https://pypi.org/project/datasets/3.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

データセット行の連続・交互分割。Python原版の `datasets.Dataset.shard` に対応します。JSONの行配列から0始まりの番号でシャードを抽出します。分割数は1から行数までです。

ワークスペースのルートで起動

```sh
cargo run --locked -p datasets-shard
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rows":[0,1,2,3,4,5,6],"count":3,"index":1,"contiguous":true}' \
  http://127.0.0.1:8086/shard
```

応答例

```json
[3,4]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `datasets_shard::shard` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port datasets-shard` を付けると単体で検証できます。

[datasets 3.6.0](https://pypi.org/project/datasets/3.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

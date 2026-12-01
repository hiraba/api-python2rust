# seqeval-entities

[English](#english) · [日本語](#日本語)

## English

Extract labeled spans from BIO and IOBES sequences. The reference is `seqeval.metrics.sequence_labeling.get_entities`. Supports O and B/I/E/S-prefixed entity types. Returns (type, start, inclusive end) in sequence order using the default prefix convention.

From the workspace root

```sh
cargo run --locked -p seqeval-entities
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"tags":["B-PER","I-PER","O","S-LOC"]}' \
  http://127.0.0.1:8219/entities
```

Example response

```json
[["PER",0,1],["LOC",3,3]]
```

Use `BIND_ADDR` to set the listen address or call `seqeval_entities::entities` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port seqeval-entities` to check this endpoint against Python.

[seqeval 1.2.2](https://pypi.org/project/seqeval/1.2.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

BIO・IOBESラベル列からスパンを抽出。Python原版の `seqeval.metrics.sequence_labeling.get_entities` に対応します。OとB/I/E/S接頭辞を持つタグから、型・開始位置・末尾を含む終了位置の組を順に返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p seqeval-entities
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"tags":["B-PER","I-PER","O","S-LOC"]}' \
  http://127.0.0.1:8219/entities
```

応答例

```json
[["PER",0,1],["LOC",3,3]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `seqeval_entities::entities` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port seqeval-entities` を付けると単体で検証できます。

[seqeval 1.2.2](https://pypi.org/project/seqeval/1.2.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

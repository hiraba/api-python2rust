# rapidfuzz-indel-distance

[English](#english) · [日本語](#日本語)

## English

Measure insertion and deletion distance. The reference is `rapidfuzz.distance.Indel.distance`. Computes the minimum insertion/deletion count over Unicode code points, for up to 16 million code-point pairs.

From the workspace root

```sh
cargo run --locked -p rapidfuzz-indel-distance
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"left":"kitten","right":"sitting"}' \
  http://127.0.0.1:8270/indel-distance
```

Example response

```json
5
```

Use `BIND_ADDR` to set the listen address or call `rapidfuzz_indel_distance::indel_distance` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port rapidfuzz-indel-distance` to check this endpoint against Python.

[rapidfuzz 3.14.6](https://pypi.org/project/rapidfuzz/3.14.6/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

挿入と削除による編集距離を計算。Python原版の `rapidfuzz.distance.Indel.distance` に対応します。Unicodeコードポイントの挿入・削除の最小回数を求めます。比較する組数は1600万までです。

ワークスペースのルートで起動

```sh
cargo run --locked -p rapidfuzz-indel-distance
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"left":"kitten","right":"sitting"}' \
  http://127.0.0.1:8270/indel-distance
```

応答例

```json
5
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `rapidfuzz_indel_distance::indel_distance` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port rapidfuzz-indel-distance` を付けると単体で検証できます。

[rapidfuzz 3.14.6](https://pypi.org/project/rapidfuzz/3.14.6/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

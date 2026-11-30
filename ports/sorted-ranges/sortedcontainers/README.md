# sortedcontainers-irange

[English](#english) · [日本語](#日本語)

## English

Select an ordered range including duplicate values. The reference is `sortedcontainers.SortedList.irange`. Sorts i64 values, selects independent inclusive or exclusive bounds, and supports reverse traversal. Null bounds are open-ended.

From the workspace root

```sh
cargo run --locked -p sortedcontainers-irange
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[4,2,1,2,3],"minimum":2,"maximum":4,"inclusive":[true,false],"reverse":false}' \
  http://127.0.0.1:8142/irange
```

Example response

```json
[2,2,3]
```

Use `BIND_ADDR` to set the listen address or call `sortedcontainers_irange::irange` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port sortedcontainers-irange` to check this endpoint against Python.

[sortedcontainers 2.4.0](https://pypi.org/project/sortedcontainers/2.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

重複を保持した整列済みの範囲抽出。Python原版の `sortedcontainers.SortedList.irange` に対応します。64ビット整数を並べ替え、両端の包含・除外と逆順を個別に指定できます。nullの端点は制限なしです。

ワークスペースのルートで起動

```sh
cargo run --locked -p sortedcontainers-irange
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[4,2,1,2,3],"minimum":2,"maximum":4,"inclusive":[true,false],"reverse":false}' \
  http://127.0.0.1:8142/irange
```

応答例

```json
[2,2,3]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `sortedcontainers_irange::irange` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port sortedcontainers-irange` を付けると単体で検証できます。

[sortedcontainers 2.4.0](https://pypi.org/project/sortedcontainers/2.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

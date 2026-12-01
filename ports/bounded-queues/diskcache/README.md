# diskcache-deque

[English](#english) · [日本語](#日本語)

## English

Replay bounded deque operations. The reference is `diskcache.Deque`. Applies append and appendleft to string items with a fixed positive capacity, then returns the queue from left to right.

From the workspace root

```sh
cargo run --locked -p diskcache-deque
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"capacity":2,"operations":[["append","a"],["append","b"],["appendleft","z"]]}' \
  http://127.0.0.1:8251/deque
```

Example response

```json
["z","a"]
```

Use `BIND_ADDR` to set the listen address or call `diskcache_deque::deque` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port diskcache-deque` to check this endpoint against Python.

[diskcache 5.6.3](https://pypi.org/project/diskcache/5.6.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

長さ制限付き両端キューの操作を再現。Python原版の `diskcache.Deque` に対応します。正の容量を指定し、文字列を左右から追加した結果を左から順に返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p diskcache-deque
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"capacity":2,"operations":[["append","a"],["append","b"],["appendleft","z"]]}' \
  http://127.0.0.1:8251/deque
```

応答例

```json
["z","a"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `diskcache_deque::deque` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port diskcache-deque` を付けると単体で検証できます。

[diskcache 5.6.3](https://pypi.org/project/diskcache/5.6.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# simpy-resource

[English](#english) · [日本語](#日本語)

## English

Simulate a first-come-first-served resource. The reference is `simpy.Resource.request and Environment.timeout`. Schedules jobs given in nondecreasing arrival order on identical servers. Returns each service start and finish time. Ties follow input order. Capacity ranges from 1 to 4096.

From the workspace root

```sh
cargo run --locked -p simpy-resource
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"capacity":2,"jobs":[[0,5],[0,2],[1,4],[3,1]]}' \
  http://127.0.0.1:8203/service-times
```

Example response

```json
[[0,5],[0,2],[2,6],[5,6]]
```

Use `BIND_ADDR` to set the listen address or call `simpy_resource::service_times` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port simpy-resource` to check this endpoint against Python.

[simpy 4.1.2](https://pypi.org/project/simpy/4.1.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

先着順の資源待ち行列をシミュレーション。Python原版の `simpy.Resource.request and Environment.timeout` に対応します。同種のサーバー1〜4096台で、到着時刻順の各ジョブの開始・終了時刻を返します。同時到着は入力順に処理します。

ワークスペースのルートで起動

```sh
cargo run --locked -p simpy-resource
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"capacity":2,"jobs":[[0,5],[0,2],[1,4],[3,1]]}' \
  http://127.0.0.1:8203/service-times
```

応答例

```json
[[0,5],[0,2],[2,6],[5,6]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `simpy_resource::service_times` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port simpy-resource` を付けると単体で検証できます。

[simpy 4.1.2](https://pypi.org/project/simpy/4.1.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

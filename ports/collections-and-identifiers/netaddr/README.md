# netaddr-merge-cidrs

[English](#english) · [日本語](#日本語)

## English

Merge IPv4 networks. The reference is `netaddr.cidr_merge`. Returns the minimal sorted set of CIDRs covering the supplied IPv4 networks. Host bits are masked.

From the workspace root

```sh
cargo run --locked -p netaddr-merge-cidrs
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"networks":["10.0.0.1/25","10.0.0.128/25","10.0.0.2/32"]}' \
  http://127.0.0.1:8390/merge-cidrs
```

Example response

```json
["10.0.0.0/24"]
```

Use `BIND_ADDR` to set the listen address or call `netaddr_merge_cidrs::merge_cidrs` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port netaddr-merge-cidrs` to check this endpoint against Python.

[netaddr 1.3.0](https://pypi.org/project/netaddr/1.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

IPv4ネットワークを集約。Python原版の `netaddr.cidr_merge` に対応します。ホスト部をマスクし、元の範囲を正確に覆う最小のCIDR列を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p netaddr-merge-cidrs
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"networks":["10.0.0.1/25","10.0.0.128/25","10.0.0.2/32"]}' \
  http://127.0.0.1:8390/merge-cidrs
```

応答例

```json
["10.0.0.0/24"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `netaddr_merge_cidrs::merge_cidrs` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port netaddr-merge-cidrs` を付けると単体で検証できます。

[netaddr 1.3.0](https://pypi.org/project/netaddr/1.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

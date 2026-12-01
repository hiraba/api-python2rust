# dns-wire-name

[English](#english) · [日本語](#日本語)

## English

Encode absolute DNS names without compression. The reference is `dns.name.from_text and Name.to_wire`. Handles ASCII letter, digit, underscore and hyphen labels, including the root. Relative spellings are completed against the root.

From the workspace root

```sh
cargo run --locked -p dns-wire-name
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"www.Example.org."}' \
  http://127.0.0.1:8252/wire-name
```

Example response

```json
[3,119,119,119,7,69,120,97,109,112,108,101,3,111,114,103,0]
```

Use `BIND_ADDR` to set the listen address or call `dns_wire_name::wire_name` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port dns-wire-name` to check this endpoint against Python.

[dnspython 2.9.2](https://pypi.org/project/dnspython/2.9.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

絶対DNS名を非圧縮形式で符号化。Python原版の `dns.name.from_text and Name.to_wire` に対応します。ASCII英数字・アンダースコア・ハイフンのラベルとルート名を扱い、末尾ドットを省略した名前もルートで終端します。

ワークスペースのルートで起動

```sh
cargo run --locked -p dns-wire-name
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"www.Example.org."}' \
  http://127.0.0.1:8252/wire-name
```

応答例

```json
[3,119,119,119,7,69,120,97,109,112,108,101,3,111,114,103,0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `dns_wire_name::wire_name` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port dns-wire-name` を付けると単体で検証できます。

[dnspython 2.9.2](https://pypi.org/project/dnspython/2.9.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# yarl-path-suffix

[English](#english) · [日本語](#日本語)

## English

Replace a URL path suffix. The reference is `yarl.URL.with_suffix`. Accepts encoded absolute paths (no scheme or authority), with an optional query and fragment. Suffixes are empty or start with a dot followed by unreserved ASCII characters. Query and fragment retention are independent.

From the workspace root

```sh
cargo run --locked -p yarl-path-suffix
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"url":"/data/report.tar.gz?rev=2#top","suffix":".xz","keep_query":true,"keep_fragment":false}' \
  http://127.0.0.1:8128/with-suffix
```

Example response

```json
"/data/report.tar.xz?rev=2"
```

Use `BIND_ADDR` to set the listen address or call `yarl_path_suffix::with_suffix` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port yarl-path-suffix` to check this endpoint against Python.

[yarl 1.25.1](https://pypi.org/project/yarl/1.25.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

URLパスの拡張子を置換。Python原版の `yarl.URL.with_suffix` に対応します。エンコード済みの絶対パスを対象にし、クエリとフラグメントを個別に保持できます。拡張子には空文字またはドットで始まるASCII非予約文字列を指定します。

ワークスペースのルートで起動

```sh
cargo run --locked -p yarl-path-suffix
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"url":"/data/report.tar.gz?rev=2#top","suffix":".xz","keep_query":true,"keep_fragment":false}' \
  http://127.0.0.1:8128/with-suffix
```

応答例

```json
"/data/report.tar.xz?rev=2"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `yarl_path_suffix::with_suffix` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port yarl-path-suffix` を付けると単体で検証できます。

[yarl 1.25.1](https://pypi.org/project/yarl/1.25.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

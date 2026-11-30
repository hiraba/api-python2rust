# docker-image-reference

[English](#english) · [日本語](#日本語)

## English

Split container image references into repository and tag or digest. The reference is `docker.utils.parse_repository_tag`. Separates literal strings using Docker SDK rules, including a registry port and digest references. A missing tag is null.

From the workspace root

```sh
cargo run --locked -p docker-image-reference
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"image":"localhost:5000/team/app:v2"}' \
  http://127.0.0.1:8103/split-reference
```

Example response

```json
["localhost:5000/team/app","v2"]
```

Use `BIND_ADDR` to set the listen address or call `docker_image_reference::split_reference` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port docker-image-reference` to check this endpoint against Python.

[docker 7.2.0](https://pypi.org/project/docker/7.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

コンテナイメージ参照をリポジトリとタグ・ダイジェストに分解。Python原版の `docker.utils.parse_repository_tag` に対応します。Docker SDKの文字列分割規則に従い、レジストリのポートとダイジェストに対応します。タグ省略時はnullです。

ワークスペースのルートで起動

```sh
cargo run --locked -p docker-image-reference
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"image":"localhost:5000/team/app:v2"}' \
  http://127.0.0.1:8103/split-reference
```

応答例

```json
["localhost:5000/team/app","v2"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `docker_image_reference::split_reference` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port docker-image-reference` を付けると単体で検証できます。

[docker 7.2.0](https://pypi.org/project/docker/7.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

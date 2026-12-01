# semver-bump

[English](#english) · [日本語](#日本語)

## English

Bump semantic versions. The reference is `semver.Version.bump_major, bump_minor and bump_patch`. Supports valid SemVer 2 versions with 64-bit core components. A bump clears prerelease and build metadata.

From the workspace root

```sh
cargo run --locked -p semver-bump
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"version":"1.9.3-rc.1","part":"minor"}' \
  http://127.0.0.1:8236/bump
```

Example response

```json
"1.10.0"
```

Use `BIND_ADDR` to set the listen address or call `semver_bump::bump` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port semver-bump` to check this endpoint against Python.

[semver 3.2.0](https://pypi.org/project/semver/3.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

セマンティックバージョンを繰り上げる。Python原版の `semver.Version.bump_major, bump_minor and bump_patch` に対応します。64ビット整数の版番号を扱い、繰り上げ時にプレリリース・ビルド情報を取り除きます。

ワークスペースのルートで起動

```sh
cargo run --locked -p semver-bump
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"version":"1.9.3-rc.1","part":"minor"}' \
  http://127.0.0.1:8236/bump
```

応答例

```json
"1.10.0"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `semver_bump::bump` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port semver-bump` を付けると単体で検証できます。

[semver 3.2.0](https://pypi.org/project/semver/3.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

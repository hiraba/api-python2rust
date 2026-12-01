# platformdirs-user-paths

[English](#english) · [日本語](#日本語)

## English

Resolve default Unix application directories. The reference is `platformdirs.unix.Unix`. Returns data, config, cache and state paths for an absolute POSIX home with no XDG overrides. App and version are optional single path components.

From the workspace root

```sh
cargo run --locked -p platformdirs-user-paths
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"home":"/home/ada","app":"viewer","version":"2"}' \
  http://127.0.0.1:8145/user-paths
```

Example response

```json
["/home/ada/.local/share/viewer/2","/home/ada/.config/viewer/2","/home/ada/.cache/viewer/2","/home/ada/.local/state/viewer/2"]
```

Use `BIND_ADDR` to set the listen address or call `platformdirs_user_paths::user_paths` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port platformdirs-user-paths` to check this endpoint against Python.

[platformdirs 4.14.9](https://pypi.org/project/platformdirs/4.14.9/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Unixのアプリ用ディレクトリを解決。Python原版の `platformdirs.unix.Unix` に対応します。XDG環境変数の指定がない場合のデータ・設定・キャッシュ・状態ディレクトリを、POSIXホームと任意のアプリ名・版から求めます。

ワークスペースのルートで起動

```sh
cargo run --locked -p platformdirs-user-paths
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"home":"/home/ada","app":"viewer","version":"2"}' \
  http://127.0.0.1:8145/user-paths
```

応答例

```json
["/home/ada/.local/share/viewer/2","/home/ada/.config/viewer/2","/home/ada/.cache/viewer/2","/home/ada/.local/state/viewer/2"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `platformdirs_user_paths::user_paths` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port platformdirs-user-paths` を付けると単体で検証できます。

[platformdirs 4.14.9](https://pypi.org/project/platformdirs/4.14.9/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

# pypiserver-index

[English](#english) · [日本語](#日本語)

## English

Point `PACKAGE_ROOT` at a directory of wheels and source archives. The server scans it recursively at startup, normalizes project names, orders releases by PEP 440 version, and hashes each distribution. Keep indexed artifacts immutable while serving. Restart after adding, replacing or removing files. Hidden entries and symbolic links are skipped.

| GET route | Response |
| --- | --- |
| `/simple/` | HTML links to the normalized project names |
| `/simple/{name}/` | Distribution links with SHA-256 fragments, or 404 for an unknown project |
| `/packages/{path}` | The indexed file as a streamed download |

The HTML index accepts wheels and source archives ending in `.tar.gz`, `.tar.bz2`, `.tar.xz` or `.zip` with PEP 440 versions. Missing slashes and noncanonical names redirect. This is a local, read-only index. You can use your own distribution directory or download one public wheel for the example below.

From the repository root

```sh
packages=$(mktemp -d)
python3 -m pip download --no-deps --only-binary=:all: --dest "$packages" idna==3.10
PACKAGE_ROOT="$packages" cargo run --locked -p pypiserver-index
```

In a second terminal

```sh
curl 'http://127.0.0.1:8010/simple/idna/'
```

Set `BIND_ADDR` to change the default listener at `127.0.0.1:8010`. Run the comparison against the pinned Python 3.11 reference on Linux or macOS.

```sh
sh tests/run_catalog_comparison.sh pypiserver
```

[pypiserver 2.4.3](https://github.com/pypiserver/pypiserver/tree/14d1e994dc4160ffb1cd36191a72dc5005cb9aef) · [Zlib](LICENSE)

## 日本語

配布用のwheelとソースアーカイブが入ったディレクトリを `PACKAGE_ROOT` に指定します。起動時に再帰的に走査し、プロジェクト名を正規化してPEP 440順に並べ、各ファイルのSHA-256を計算します。配信中はファイルを固定し、追加・差し替え・削除の後は再起動してください。隠しファイルとシンボリックリンクは読み飛ばします。

| GET パス | 応答 |
| --- | --- |
| `/simple/` | 正規化したプロジェクト名へのHTMLリンク |
| `/simple/{name}/` | SHA-256付き配布リンク。未知の名前は404 |
| `/packages/{path}` | 登録済みファイルのストリーミング配信 |

対象はPEP 440のバージョンを持つwheelと、末尾が `.tar.gz`・`.tar.bz2`・`.tar.xz`・`.zip` のソースアーカイブです。末尾のスラッシュや名前の表記違いはリダイレクトします。読み取り専用のローカル索引として使えます。以下は公開wheelを1件取得して試す例です。

リポジトリのルートから起動

```sh
packages=$(mktemp -d)
python3 -m pip download --no-deps --only-binary=:all: --dest "$packages" idna==3.10
PACKAGE_ROOT="$packages" cargo run --locked -p pypiserver-index
```

別のターミナルから取得

```sh
curl 'http://127.0.0.1:8010/simple/idna/'
```

待受先は既定で `127.0.0.1:8010` です。`BIND_ADDR` で変更できます。Linux・macOSでPython 3.11を用意すると、固定した原版との比較テストを実行できます。

```sh
sh tests/run_catalog_comparison.sh pypiserver
```

[pypiserver 2.4.3](https://github.com/pypiserver/pypiserver/tree/14d1e994dc4160ffb1cd36191a72dc5005cb9aef) · [Zlib](LICENSE)

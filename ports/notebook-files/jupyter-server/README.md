# jupyter-contents

[English](#english) · [日本語](#日本語)

## English

Set `NOTEBOOK_ROOT` to your notebook directory and `JUPYTER_TOKEN` to a nonempty token. Use `Authorization: token <value>` or `Authorization: Bearer <value>` on requests. The token below is for the bundled loopback demo.

Use `GET /api/contents` for the root and `GET /api/contents/{path}` for a directory or an nbformat 4 notebook. The default `content=1` returns JSON notebook content or a directory listing. Set `content=0` for metadata only. Listings include visible subdirectories and notebooks. Missing paths return 404, invalid content flags return 400 and a missing or incorrect token returns 403.

Code cells are marked untrusted and models report `writable: false`. Multiline source, stream output and MIME bundle text are joined as in the upstream reader. Notebook input is limited to 32 MiB. This port serves existing notebooks without starting kernels.

From the repository root

```sh
NOTEBOOK_ROOT=ports/notebook-files/jupyter-server/example JUPYTER_TOKEN=local-demo-token cargo run --locked -p jupyter-contents
```

In a second terminal

```sh
curl -H 'Authorization: token local-demo-token' 'http://127.0.0.1:8011/api/contents/sample.ipynb?content=1'
```

Set `BIND_ADDR` to change the default listener at `127.0.0.1:8011`. Run the comparison against the pinned Python 3.11 reference on Linux or macOS.

```sh
sh tests/run_catalog_comparison.sh jupyter
```

[Jupyter Server 2.21.1](https://github.com/jupyter-server/jupyter_server/tree/ca88f7e002cb545bebec3c91ac1bb9bed955fe34/jupyter_server/services/contents) · [BSD-3-Clause](LICENSE)

## 日本語

ノートブックのディレクトリを `NOTEBOOK_ROOT`、空でないトークンを `JUPYTER_TOKEN` に指定します。リクエストには `Authorization: token <値>` または `Authorization: Bearer <値>` を付けてください。以下のトークンはローカルのサンプル用です。

ルートは `GET /api/contents`、ディレクトリやnbformat 4のノートブックは `GET /api/contents/{path}` で取得します。既定の `content=1` は本文または一覧、`content=0` はメタデータだけを返します。一覧の対象は可視のサブディレクトリとノートブックです。存在しないパスは404、不正なcontent指定は400、認証エラーは403です。

読み取り専用のため `writable: false` を返し、コードセルは未信頼として扱います。複数行のソース、ストリーム出力、MIMEデータ内の文字列を原版に合わせて結合します。入力は1件32 MiBまでです。カーネルの起動やセル実行は行いません。

リポジトリのルートから起動

```sh
NOTEBOOK_ROOT=ports/notebook-files/jupyter-server/example JUPYTER_TOKEN=local-demo-token cargo run --locked -p jupyter-contents
```

別のターミナルから取得

```sh
curl -H 'Authorization: token local-demo-token' 'http://127.0.0.1:8011/api/contents/sample.ipynb?content=1'
```

待受先は既定で `127.0.0.1:8011` です。`BIND_ADDR` で変更できます。Linux・macOSでPython 3.11を用意すると、固定した原版との比較テストを実行できます。

```sh
sh tests/run_catalog_comparison.sh jupyter
```

[Jupyter Server 2.21.1](https://github.com/jupyter-server/jupyter_server/tree/ca88f7e002cb545bebec3c91ac1bb9bed955fe34/jupyter_server/services/contents) · [BSD-3-Clause](LICENSE)

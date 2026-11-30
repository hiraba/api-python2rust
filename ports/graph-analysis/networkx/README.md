# networkx-components

[English](#english) · [日本語](#日本語)

## English

Partition an undirected graph into connected components, including isolated nodes.

Supply string pairs in `edges` and optionally an explicit `nodes` list for isolated nodes. Repeated edges and self-loops are accepted. The HTTP representation sorts each component and orders components by their smallest node, so results can be compared directly.

The Rust library entry point is `networkx_components::connected_components`. The local HTTP adapter accepts `POST /connected-components`. Start it from the workspace root.

```sh
cargo run --locked -p networkx-components
```

In a second terminal

```sh
curl --fail -H 'Content-Type: application/json' -d '{"nodes":["A","B","C"],"edges":[["A","B"]]}' http://127.0.0.1:8018/connected-components
```

Set `BIND_ADDR` to change the local address. Use Python 3.12 to run this port’s comparison from the workspace root.

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p networkx-components
.venv-libraries/bin/python tests/compare_libraries.py --port networkx-components
```

[NetworkX 3.7](https://pypi.org/project/networkx/3.7/) · [Rust example](src/lib.rs) · [API](https://networkx.org/documentation/stable/reference/algorithms/generated/networkx.algorithms.components.connected_components.html) · [BSD-3-Clause](LICENSE)

## 日本語

無向グラフを孤立点も含めて連結成分に分割。

`edges` に文字列のペアを渡します。孤立点は `nodes` に含めます。重複辺・自己ループに対応します。JSONでは各成分内をソートし、成分を最小ノード名の順に並べます。

Rustの呼び出し先は `networkx_components::connected_components`、HTTPで試すパスは `POST /connected-components` です。ワークスペースのルートから起動します。

```sh
cargo run --locked -p networkx-components
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' -d '{"nodes":["A","B","C"],"edges":[["A","B"]]}' http://127.0.0.1:8018/connected-components
```

`BIND_ADDR` で待受先を変更できます。Python 3.12を用意し、次のコマンドでこの移植と原版を比較できます。

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --locked -p networkx-components
.venv-libraries/bin/python tests/compare_libraries.py --port networkx-components
```

[NetworkX 3.7](https://pypi.org/project/networkx/3.7/) · [Rustの使用例](src/lib.rs) · [API](https://networkx.org/documentation/stable/reference/algorithms/generated/networkx.algorithms.components.connected_components.html) · [BSD-3-Clause](LICENSE)

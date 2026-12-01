# Python APIs in Rust

[English](#english) · [日本語](#日本語)

## English

Rust implementations of 14 Python HTTP API subsets and 400 Python library API subsets. Every port runs independently. The library ports expose their functions in Rust and include a local HTTP adapter for trying them from a terminal.

### Available ports

| Use case | Upstream | Implemented scope | Rust port and usage | License |
| --- | --- | --- | --- | --- |
| Task management | [Flask-RESTful 0.3.10](https://github.com/flask-restful/flask-restful/blob/88cce53a8cd65830bf1815185a42ba24e5db78c6/examples/todo.py) | List, fetch, create, update and delete tasks in the official ToDo example | [todo-api](ports/task-management/todo/) | BSD-3-Clause |
| HTTP diagnostics | [httpbin 0.10.4](https://github.com/psf/httpbin/blob/f7b02ae1c6f760a26d08e0e080097e6c9b2cc923/httpbin/core.py) | Inspect IP and User-Agent, generate a UUID v4 and serve robots.txt | [httpbin-inspect](ports/http-diagnostics/httpbin/) | MIT or ISC |
| SQLite data publishing | [Datasette 0.65.1](https://github.com/simonw/datasette/tree/b9bcd6b6aefe77539abf10c073c1f6666f464e01) | Export ordinary tables as an array of row objects or first-column values | [datasette-rows](ports/data-publishing/datasette/) | Apache-2.0 |
| QR code generation | [qrgen-api 0.1.0](https://github.com/sen-ltd/qrgen-api/tree/a64b71cd5d5334b5101978818015820cf24af20d) | Generate PNG or SVG via GET or POST with configurable colors, border and error correction | [qrgen-api-rs](ports/qr-generation/qrgen/) | MIT |
| Text conversion | [mini-tools](https://github.com/wminno/mini-tools/blob/c2880774572dd8056e394795a2bf595afc9c875b/server.py) | Create URL slugs, calculate four digests, and encode or decode Base64 | [mini-text-tools](ports/text-processing/mini-tools/) | MIT |
| Music libraries | [beets](https://github.com/beetbox/beets/blob/61ae14e0f7291df1588b300b2ac72072bb697950/docs/plugins/web.rst) | List and fetch tracks; count tracks and albums in a beets SQLite library. | [beets-library](ports/music-library/beets/) | MIT |
| Image resizing | [thumbor](https://github.com/thumbor/thumbor/blob/3c8f2c5515f126a397ec8987fd5c4a98421c96be/docs/usage.md) | Fit local PNGs inside a bounding box, preserving aspect ratio. | [thumbor-fit](ports/image-resizing/thumbor/) | MIT |
| Scheduled job monitoring | [healthchecks](https://github.com/healthchecks/healthchecks/blob/9fc1695a25d2dfca8ae6b2f1948f297c3b26e1ac/hc/api/tests/test_list_checks.py) | List a project’s read-only checks by tag or slug. | [healthchecks-list](ports/job-monitoring/healthchecks/) | BSD-3-Clause |
| Fitness catalogs | [wger](https://github.com/wger-project/wger/blob/6a8c5f7d67b50fe12f833b09dd67b47f527c65bf/wger/exercises/api/views.py) | List exercise categories and equipment with offset pagination. | [wger-catalog](ports/fitness-catalog/wger/) | AGPL-3.0-or-later |
| Release tracking | [anitya](https://github.com/fedora-infra/anitya/blob/2852048f14ccd25164e80f612fc5a14e0d4dc930/anitya/api_v2.py) | Page and filter release project records with version histories. | [anitya-projects](ports/release-tracking/anitya/) | GPL-2.0-or-later |
| Package distribution | [pypiserver 2.4.3](https://github.com/pypiserver/pypiserver/tree/14d1e994dc4160ffb1cd36191a72dc5005cb9aef) | Browse a local Python package index and download distributions with SHA-256 links | [pypiserver-index](ports/package-index/pypiserver/) | Zlib |
| Notebook browsing | [Jupyter Server 2.21.1](https://github.com/jupyter-server/jupyter_server/tree/ca88f7e002cb545bebec3c91ac1bb9bed955fe34/jupyter_server/services/contents) | Read nbformat 4 notebooks and directory metadata with token authentication | [jupyter-contents](ports/notebook-files/jupyter-server/) | BSD-3-Clause |
| Calendar events | [Radicale 3.9.2](https://github.com/Kozea/Radicale/tree/c21fa452214211a487536d963cd659b86dd752a5/radicale/app) | Read individual iCalendar resources with stable ETags | [radicale-events](ports/calendar-sync/radicale/) | GPL-3.0-or-later |
| Map layer discovery | [MapProxy 8.1.1](https://github.com/mapproxy/mapproxy/tree/f75c3b4e6da939f0f1d6f02e06c6fa47ad55fc57/mapproxy/service) | Serve WMS 1.1.1 discovery XML from a MapProxy YAML configuration | [mapproxy-capabilities](ports/map-services/mapproxy/) | Apache-2.0 |

### Library ports

| Use case | Reference release | Implemented function | Rust crate and usage | License |
| --- | --- | --- | --- | --- |
| Histogram counts | [NumPy 2.5.5](https://pypi.org/project/numpy/2.5.5/) | Count nonnegative integer values, with optional weights and a minimum bin count. | [numpy-bincount](ports/numerical-counting/numpy/) | BSD-3-Clause |
| Categorical encoding | [pandas 3.1.1](https://pypi.org/project/pandas/3.1.1/) | Encode an array of strings and nulls into integer codes and unique values. | [pandas-factorize](ports/categorical-data/pandas/) | BSD-3-Clause |
| Vector distances | [SciPy 1.18.1](https://pypi.org/project/scipy/1.18.1/) | Compute weighted Euclidean and Manhattan distances for equal-length vectors. | [scipy-distance](ports/vector-distances/scipy/) | BSD-3-Clause |
| Classification metrics | [scikit-learn 1.9.1](https://pypi.org/project/scikit-learn/1.9.1/) | Build confusion matrices for integer classes with label selection and normalization. | [sklearn-confusion](ports/classification-metrics/scikit-learn/) | BSD-3-Clause |
| Graph analysis | [NetworkX 3.7](https://pypi.org/project/networkx/3.7/) | Partition an undirected graph into connected components, including isolated nodes. | [networkx-components](ports/graph-analysis/networkx/) | BSD-3-Clause |
| Image orientation | [Pillow 13.0.0](https://pypi.org/project/Pillow/13.0.0/) | Mirror and flip PNGs while preserving decoded RGBA pixels. | [pillow-orientation](ports/image-orientation/pillow/) | MIT-CMU |
| Integer divisors | [SymPy 1.14.0](https://pypi.org/project/sympy/1.14.0/) | Enumerate the positive divisors of signed 32-bit integers, optionally excluding the number itself. | [sympy-divisors](ports/number-theory/sympy/) | BSD-3-Clause |
| Color conversion | [Matplotlib 3.11.2](https://pypi.org/project/matplotlib/3.11.2/) | Convert batches of normalized RGB triples to HSV and back. | [matplotlib-colors](ports/color-conversion/matplotlib/) | Matplotlib |
| Token sequences | [NLTK 3.10.4](https://pypi.org/project/nltk/3.10.4/) | Extract contiguous n-grams with optional left and right padding. | [nltk-ngrams](ports/token-sequences/nltk/) | Apache-2.0 |
| HTML text extraction | [Beautiful Soup 4.15.0](https://pypi.org/project/beautifulsoup4/4.15.0/) | Extract text from HTML5 documents with a separator and optional per-node whitespace stripping. | [beautifulsoup-text](ports/html-text/beautifulsoup/) | MIT |

### Web and templates

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Unicode and ASCII URL slugs | [Django 6.1.3](https://pypi.org/project/Django/6.1.3/) | `django.utils.text.slugify` | [django-slug](ports/web-text/django/) | BSD-3-Clause |
| Nested configuration from supplied environment strings | [Flask 3.1.3](https://pypi.org/project/Flask/3.1.3/) | `flask.Config.from_prefixed_env` | [flask-config](ports/app-config/flask/) | BSD-3-Clause |
| POSIX filename normalization | [Werkzeug 3.1.9](https://pypi.org/project/Werkzeug/3.1.9/) | `werkzeug.utils.secure_filename` | [werkzeug-filename](ports/filenames/werkzeug/) | BSD-3-Clause |
| Parse HTTP Link headers and their parameters | [requests 2.34.2](https://pypi.org/project/requests/2.34.2/) | `requests.utils.parse_header_links` | [requests-links](ports/http-headers/requests/) | Apache-2.0 |
| Decode grouped multi-value query parameters | [httpx 0.29.0](https://pypi.org/project/httpx/0.29.0/) | `httpx.QueryParams.multi_items` | [httpx-query](ports/query-strings/httpx/) | BSD-3-Clause |
| Compute retry backoff from redirect history | [urllib3 2.8.0](https://pypi.org/project/urllib3/2.8.0/) | `urllib3.util.Retry.get_backoff_time` | [urllib3-backoff](ports/retry-timing/urllib3/) | MIT |
| Match typed route templates against paths | [starlette 1.10.0](https://pypi.org/project/starlette/1.10.0/) | `starlette.routing.compile_path` | [starlette-routes](ports/url-routing/starlette/) | BSD-3-Clause |
| Batch template data into rows with optional fill | [Jinja2 3.1.6](https://pypi.org/project/Jinja2/3.1.6/) | `jinja2.filters.do_batch` | [jinja-batch](ports/template-data/jinja2/) | BSD-3-Clause |
| Escape HTML metacharacters in plain strings | [MarkupSafe 3.0.4](https://pypi.org/project/MarkupSafe/3.0.4/) | `markupsafe.escape` | [markupsafe-escape](ports/markup-escaping/markupsafe/) | BSD-3-Clause |
| Project JSON fields and omit null values | [fastapi 0.165.0](https://pypi.org/project/fastapi/0.165.0/) | `fastapi.encoders.jsonable_encoder` | [fastapi-encoder](ports/json-encoding/fastapi/) | MIT |

### Data formats and validation

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Render connection URLs with percent encoding and password masking | [SQLAlchemy 2.1.9](https://pypi.org/project/SQLAlchemy/2.1.9/) | `sqlalchemy.engine.URL.render_as_string` | [sqlalchemy-url](ports/database-urls/sqlalchemy/) | MIT |
| Parse decimal and binary byte or bit quantities | [pydantic 2.14.4](https://pypi.org/project/pydantic/2.14.4/) | `pydantic.ByteSize` | [pydantic-bytes](ports/unit-parsing/pydantic/) | MIT |
| Validate nested JSON using a local subset of Draft 2020-12 | [jsonschema 4.26.0](https://pypi.org/project/jsonschema/4.26.0/) | `jsonschema.Draft202012Validator.is_valid` | [jsonschema-core](ports/schema-validation/jsonschema/) | MIT |
| Resolve escaped JSON Pointer paths through documents | [jsonpointer 3.12](https://pypi.org/project/jsonpointer/3.12/) | `jsonpointer.resolve_pointer` | [jsonpointer-resolve](ports/json-navigation/jsonpointer/) | BSD-3-Clause |
| Apply RFC 6902 operations to a JSON document | [jsonpatch 1.48](https://pypi.org/project/jsonpatch/1.48/) | `jsonpatch.apply_patch` | [jsonpatch-apply](ports/json-editing/jsonpatch/) | BSD-3-Clause |
| Decode TOML tables, arrays and scalar values | [tomli 2.5.0](https://pypi.org/project/tomli/2.5.0/) | `tomli.loads` | [tomli-read](ports/toml-data/tomli/) | MIT |
| Normalize and sort PEP 440 versions | [packaging 26.4](https://pypi.org/project/packaging/26.4/) | `packaging.version.Version` | [packaging-versions](ports/version-ordering/packaging/) | Apache-2.0 OR BSD-2-Clause |
| Decode Excel A1 cell, row and column ranges | [openpyxl 3.1.5](https://pypi.org/project/openpyxl/3.1.5/) | `openpyxl.utils.cell.range_boundaries` | [openpyxl-ranges](ports/spreadsheet-addresses/openpyxl/) | MIT |
| Update nested mappings without changing the input | [toolz 1.2.0](https://pypi.org/project/toolz/1.2.0/) | `toolz.dicttoolz.assoc_in` | [toolz-assoc](ports/nested-data/toolz/) | BSD-3-Clause |

### Developer tools and formatting

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Compare sequences using relative and absolute tolerances | [pytest 9.2.0](https://pypi.org/project/pytest/9.2.0/) | `pytest.approx` | [pytest-approx](ports/numeric-testing/pytest/) | MIT |
| Validate or clamp integer CLI values with open or closed bounds | [click 8.5.1](https://pypi.org/project/click/8.5.1/) | `click.IntRange.convert` | [click-int-range](ports/cli-parameters/click/) | BSD-3-Clause |
| Format byte counts in decimal SI units | [rich 15.0.0](https://pypi.org/project/rich/15.0.0/) | `rich.filesize.decimal` | [rich-filesize](ports/display-formatting/rich/) | MIT |
| Format standard lists in four locales | [Babel 2.19.0](https://pypi.org/project/Babel/2.19.0/) | `babel.lists.format_list` | [babel-lists](ports/internationalization/babel/) | BSD-3-Clause |
| Replay reads, writes and deletions in an LRU cache | [cachetools 8.0.4](https://pypi.org/project/cachetools/8.0.4/) | `cachetools.LRUCache` | [cachetools-lru](ports/cache-policies/cachetools/) | MIT |
| Generate clamped exponential retry schedules | [tenacity 9.2.1](https://pypi.org/project/tenacity/9.2.1/) | `tenacity.wait_exponential` | [tenacity-wait](ports/retry-schedules/tenacity/) | Apache-2.0 |

### Dates, text and signals

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Shift calendar dates using relative months, years and days | [python-dateutil 4.0.0](https://pypi.org/project/python-dateutil/4.0.0/) | `dateutil.relativedelta.relativedelta` | [dateutil-shift](ports/calendar-arithmetic/dateutil/) | BSD-3-Clause |
| Compute Unicode edit and padded Hamming distances | [textdistance 4.6.3](https://pypi.org/project/textdistance/4.6.3/) | `textdistance.levenshtein / hamming` | [textdistance-edit](ports/string-distance/textdistance/) | MIT |
| Slide padded windows with configurable width and step | [more-itertools 11.2.1](https://pypi.org/project/more-itertools/11.2.1/) | `more_itertools.windowed` | [more-itertools-window](ports/sequence-windows/more-itertools/) | MIT |
| Render Markdown headings, paragraphs, emphasis and code | [mistune 3.4.0](https://pypi.org/project/mistune/3.4.0/) | `mistune.create_markdown` | [mistune-blocks](ports/markdown-rendering/mistune/) | BSD-3-Clause |
| Single-level Haar wavelet approximation and detail coefficients | [PyWavelets 1.10.0](https://pypi.org/project/PyWavelets/1.10.0/) | `pywt.dwt` | [pywavelets-haar](ports/signal-analysis/pywavelets/) | MIT |

### Messaging, HTTP and monitoring

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Capped exponential retry delays | [celery 5.7.0](https://pypi.org/project/celery/5.7.0/) | `celery.utils.time.get_exponential_backoff_interval` | [celery-backoff](ports/task-retries/celery/) | BSD-3-Clause |
| Decompress zlib message bodies | [kombu 5.7.0](https://pypi.org/project/kombu/5.7.0/) | `kombu.compression.decompress` | [kombu-inflate](ports/message-compression/kombu/) | BSD-3-Clause |
| Route Redis Cluster keys to hash slots | [redis 8.2.0](https://pypi.org/project/redis/8.2.0/) | `redis.crc.key_slot` | [redis-keyslot](ports/cluster-routing/redis/) | MIT |
| Accumulate cumulative histogram bucket counts | [prometheus-client 0.26.0](https://pypi.org/project/prometheus-client/0.26.0/) | `prometheus_client.Histogram.observe` | [prometheus-histogram](ports/monitoring-metrics/prometheus-client/) | Apache-2.0 AND BSD-2-Clause |
| Encode UTF-8 query components | [tornado 6.6.1](https://pypi.org/project/tornado/6.6.1/) | `tornado.escape.url_escape` | [tornado-url-escape](ports/url-encoding/tornado/) | Apache-2.0 |
| Encode an HTTP Basic credentials header | [aiohttp 3.14.5](https://pypi.org/project/aiohttp/3.14.5/) | `aiohttp.encode_basic_auth` | [aiohttp-basic-auth](ports/http-auth-encoding/aiohttp/) | Apache-2.0 AND MIT |
| Look up every value for a repeated key | [multidict 7.2.1](https://pypi.org/project/multidict/7.2.1/) | `multidict.MultiDict.getall` | [multidict-values](ports/multi-value-maps/multidict/) | Apache-2.0 |

### Text, documents and formatting

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Format English ordinal numbers | [humanize 4.17.0](https://pypi.org/project/humanize/4.17.0/) | `humanize.ordinal` | [humanize-ordinal](ports/number-formatting/humanize/) | MIT |
| Convert class names and acronyms to snake case | [inflection 0.5.1](https://pypi.org/project/inflection/0.5.1/) | `inflection.underscore` | [inflection-underscore](ports/identifier-naming/inflection/) | MIT |
| Render TSV tables from string rows | [tabulate 0.10.0](https://pypi.org/project/tabulate/0.10.0/) | `tabulate.tabulate` | [tabulate-tsv](ports/table-export/tabulate/) | MIT |
| Tokenize lines of unified and context diffs | [Pygments 2.21.0](https://pypi.org/project/Pygments/2.21.0/) | `pygments.lexers.diff.DiffLexer.get_tokens_unprocessed` | [pygments-diff](ports/diff-highlighting/pygments/) | BSD-2-Clause |
| Escape text for Markdown HTML output | [markdown-it-py 4.3.0](https://pypi.org/project/markdown-it-py/4.3.0/) | `markdown_it.common.utils.escapeHtml` | [markdown-it-escape](ports/markdown-escaping/markdown-it-py/) | MIT |
| Generate Docutils document identifiers | [docutils 0.23](https://pypi.org/project/docutils/0.23/) | `docutils.nodes.make_id` | [docutils-id](ports/document-anchors/docutils/) | BSD-3-Clause |

### Arrays, statistics and imaging

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Compute successive differences along one dimension | [xarray 2026.9.0](https://pypi.org/project/xarray/2026.9.0/) | `xarray.DataArray.diff` | [xarray-diff](ports/array-differences/xarray/) | Apache-2.0 |
| Extract flattened rectangular image patches | [einops 0.8.2](https://pypi.org/project/einops/0.8.2/) | `einops.rearrange` | [einops-patches](ports/array-layout/einops/) | MIT |
| Desaturate RGB colors at constant HSL lightness | [seaborn 0.13.2](https://pypi.org/project/seaborn/0.13.2/) | `seaborn.desaturate` | [seaborn-desaturate](ports/palette-adjustment/seaborn/) | BSD-3-Clause |
| Build regression matrices of lagged observations | [statsmodels 0.15.0](https://pypi.org/project/statsmodels/0.15.0/) | `statsmodels.tsa.tsatools.lagmat` | [statsmodels-lagmat](ports/time-series-design/statsmodels/) | BSD-3-Clause |
| Plan regular chunks for multidimensional arrays | [dask 2026.11.0](https://pypi.org/project/dask/2026.11.0/) | `dask.array.core.normalize_chunks` | [dask-chunks](ports/array-partitioning/dask/) | BSD-3-Clause |
| Convert memory-budget strings to bytes | [joblib 1.6.0](https://pypi.org/project/joblib/1.6.0/) | `joblib.disk.memstr_to_bytes` | [joblib-memory](ports/memory-budgets/joblib/) | BSD-3-Clause |
| Rescale and clip floating-point pixel intensities | [scikit-image 0.26.0](https://pypi.org/project/scikit-image/0.26.0/) | `skimage.exposure.rescale_intensity` | [skimage-intensity](ports/image-intensity/scikit-image/) | BSD-3-Clause |

### Configuration, files and structured data

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Invert one-to-one string mappings | [bidict 0.24.1](https://pypi.org/project/bidict/0.24.1/) | `bidict.bidict.inverse` | [bidict-inverse](ports/bidirectional-maps/bidict/) | MPL-2.0 |
| Deserialize boolean fields using Marshmallow tokens | [marshmallow 4.4.0](https://pypi.org/project/marshmallow/4.4.0/) | `marshmallow.fields.Boolean.deserialize` | [marshmallow-boolean](ports/boolean-fields/marshmallow/) | MIT |
| Infer built-in compression from POSIX paths | [fsspec 2026.9.0](https://pypi.org/project/fsspec/2026.9.0/) | `fsspec.utils.infer_compression` | [fsspec-compression](ports/file-formats/fsspec/) | BSD-3-Clause |
| Sort JSON objects by a string-valued field | [jmespath 1.1.0](https://pypi.org/project/jmespath/1.1.0/) | `jmespath.search (sort_by)` | [jmespath-sort-by](ports/json-ordering/jmespath/) | MIT |
| Find the first and last dates of a calendar period | [arrow 1.4.0](https://pypi.org/project/arrow/1.4.0/) | `arrow.Arrow.span` | [arrow-span](ports/calendar-periods/arrow/) | Apache-2.0 |
| Partition JSON arrays into successive chunks | [boltons 26.2.0](https://pypi.org/project/boltons/26.2.0/) | `boltons.iterutils.chunked` | [boltons-chunked](ports/sequence-chunks/boltons/) | BSD-3-Clause |
| Apply indexed updates to a persistent vector | [pyrsistent 0.20.0](https://pypi.org/project/pyrsistent/0.20.0/) | `pyrsistent.PVector.set` | [pyrsistent-vector](ports/persistent-sequences/pyrsistent/) | MIT |
| Expand dotenv placeholders using a supplied mapping | [python-dotenv 1.2.4](https://pypi.org/project/python-dotenv/1.2.4/) | `dotenv.variables.parse_variables` | [dotenv-expand](ports/config-interpolation/python-dotenv/) | BSD-3-Clause |
| Encode zero-based positions as Excel A1 references | [xlsxwriter 3.3.5](https://pypi.org/project/xlsxwriter/3.3.5/) | `xlsxwriter.utility.xl_rowcol_to_cell` | [xlsxwriter-cell](ports/spreadsheet-references/xlsxwriter/) | BSD-2-Clause |
| Encode bytes as unpadded URL-safe Base64 | [itsdangerous 2.2.0](https://pypi.org/project/itsdangerous/2.2.0/) | `itsdangerous.encoding.base64_encode` | [itsdangerous-base64](ports/url-safe-encoding/itsdangerous/) | BSD-3-Clause |

### Machine learning and audio features

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Map raw bytes into the GPT-2 tokenizer alphabet | [transformers 4.49.0](https://pypi.org/project/transformers/4.49.0/) | `transformers.models.gpt2.tokenization_gpt2.bytes_to_unicode` | [transformers-byte-alphabet](ports/tokenizer-preprocessing/transformers/) | Apache-2.0 |
| Plan model-weight shards from ordered tensor sizes | [huggingface-hub 0.36.0](https://pypi.org/project/huggingface-hub/0.36.0/) | `huggingface_hub.split_state_dict_into_shards_factory` | [hf-weight-shards](ports/model-storage/huggingface-hub/) | Apache-2.0 |
| Select contiguous or interleaved dataset rows | [datasets 3.6.0](https://pypi.org/project/datasets/3.6.0/) | `datasets.Dataset.shard` | [datasets-shard](ports/dataset-partitioning/datasets/) | Apache-2.0 |
| Calculate the binary geometric mean of sensitivity and specificity | [imbalanced-learn 0.14.2](https://pypi.org/project/imbalanced-learn/0.14.2/) | `imblearn.metrics.geometric_mean_score` | [imblearn-gmean](ports/imbalanced-metrics/imbalanced-learn/) | MIT |
| Apply the median stopping rule to trial histories | [optuna 5.1.0](https://pypi.org/project/optuna/5.1.0/) | `optuna.pruners.MedianPruner.prune` | [optuna-median](ports/trial-pruning/optuna/) | MIT |
| Resolve overlapping token spans longest first | [spacy 3.8.18](https://pypi.org/project/spacy/3.8.18/) | `spacy.util.filter_spans` | [spacy-filter-spans](ports/token-spans/spacy/) | MIT |
| Compute cosine similarity of sparse feature vectors | [gensim 4.4.0](https://pypi.org/project/gensim/4.4.0/) | `gensim.matutils.cossim` | [gensim-cossim](ports/sparse-similarity/gensim/) | LGPL-2.1-only |
| Convert frequencies to Slaney or HTK mel units | [librosa 1.0.1](https://pypi.org/project/librosa/1.0.1/) | `librosa.hz_to_mel` | [librosa-mel](ports/audio-frequency/librosa/) | ISC |

### Data, visualization and geometry

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Quote multipart SQL identifiers by dialect | [sqlglot 30.35.0](https://pypi.org/project/sqlglot/30.35.0/) | `sqlglot.exp.to_identifier` | [sqlglot-identifiers](ports/sql-identifiers/sqlglot/) | MIT |
| Project and reorder named table columns | [petl 1.8.0](https://pypi.org/project/petl/1.8.0/) | `petl.cut` | [petl-cut](ports/table-projection/petl/) | MIT |
| Parse Vega-Lite field shorthand | [altair 6.3.0](https://pypi.org/project/altair/6.3.0/) | `altair.utils.parse_shorthand` | [altair-shorthand](ports/chart-encodings/altair/) | BSD-3-Clause |
| Sample an RGB color scale | [plotly 7.2.0](https://pypi.org/project/plotly/7.2.0/) | `plotly.colors.sample_colorscale` | [plotly-colorscale](ports/color-interpolation/plotly/) | MIT |
| Select evenly spaced colors from a palette | [bokeh 3.10.2](https://pypi.org/project/bokeh/3.10.2/) | `bokeh.palettes.linear_palette` | [bokeh-linear-palette](ports/palette-sampling/bokeh/) | BSD-3-Clause |
| Find bounds of nested map coordinates | [folium 1.0.0](https://pypi.org/project/folium/1.0.0/) | `folium.utilities.get_bounds` | [folium-bounds](ports/map-extents/folium/) | MIT |
| Compute spherical great-circle distances | [geopy 2.5.0](https://pypi.org/project/geopy/2.5.0/) | `geopy.distance.great_circle` | [geopy-great-circle](ports/geographic-distance/geopy/) | MIT |
| Locate a point along a 2D polyline | [shapely 2.2.0](https://pypi.org/project/shapely/2.2.0/) | `shapely.line_interpolate_point` | [shapely-interpolate](ports/linear-referencing/shapely/) | BSD-3-Clause |

### Web, infrastructure and developer tools

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Read entries in sitemap and sitemap-index XML | [Scrapy 2.20.0](https://pypi.org/project/Scrapy/2.20.0/) | `scrapy.utils._sitemap.Sitemap` | [scrapy-sitemap](ports/sitemap-reading/scrapy/) | BSD-3-Clause |
| Keep or remove URL query parameters | [w3lib 2.6.0](https://pypi.org/project/w3lib/2.6.0/) | `w3lib.url.url_query_cleaner` | [w3lib-query-cleaner](ports/query-filtering/w3lib/) | BSD-3-Clause |
| Encode JSON data as DynamoDB attribute values | [boto3 1.44.15](https://pypi.org/project/boto3/1.44.15/) | `boto3.dynamodb.types.TypeSerializer.serialize` | [boto3-dynamodb-types](ports/dynamodb-encoding/boto3/) | Apache-2.0 |
| Split container image references into repository and tag or digest | [docker 7.2.0](https://pypi.org/project/docker/7.2.0/) | `docker.utils.parse_repository_tag` | [docker-image-reference](ports/container-references/docker/) | Apache-2.0 |
| Parse CPU and memory quantities as exact decimals | [kubernetes 37.0.3](https://pypi.org/project/kubernetes/37.0.3/) | `kubernetes.utils.quantity.parse_quantity` | [kubernetes-quantity](ports/resource-quantities/kubernetes/) | Apache-2.0 |
| Recursively merge configuration dictionaries | [ansible-core 2.21.6](https://pypi.org/project/ansible-core/2.21.6/) | `ansible.utils.vars.merge_hash` | [ansible-merge](ports/config-merging/ansible-core/) | GPL-3.0-or-later |
| Pack covered line numbers into a bitmap | [coverage 7.18.0](https://pypi.org/project/coverage/7.18.0/) | `coverage.numbits.nums_to_numbits` | [coverage-line-bits](ports/coverage-storage/coverage/) | Apache-2.0 |
| Filter documentation paths by glob | [Sphinx 9.1.1](https://pypi.org/project/Sphinx/9.1.1/) | `sphinx.util.matching.patfilter` | [sphinx-path-filter](ports/documentation-paths/sphinx/) | BSD-2-Clause |
| Clip formatting ranges to source lines | [black 26.10.1](https://pypi.org/project/black/26.10.1/) | `black.ranges.sanitized_lines` | [black-line-ranges](ports/formatting-ranges/black/) | MIT |
| Sort import names by natural numeric order | [isort 9.0.2](https://pypi.org/project/isort/9.0.2/) | `isort.sorting.naturally` | [isort-natural](ports/import-ordering/isort/) | MIT |

### Media, games and XML

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Detect silent intervals in PCM audio | [pydub 0.25.1](https://pypi.org/project/pydub/0.25.1/) | `pydub.silence.detect_silence` | [pydub-silence](ports/audio-segmentation/pydub/) | MIT |
| Encode ID3 syncsafe size integers | [mutagen 1.48.1](https://pypi.org/project/mutagen/1.48.1/) | `mutagen.id3.BitPaddedInt.to_str` | [mutagen-syncsafe](ports/audio-tag-integers/mutagen/) | GPL-2.0-or-later |
| Find attacked squares from a chess position | [chess 1.11.2](https://pypi.org/project/chess/1.11.2/) | `chess.Board.attacks` | [chess-attacks](ports/board-geometry/chess/) | GPL-3.0-or-later |
| Split XML expanded names into namespace and local name | [lxml 6.2.1](https://pypi.org/project/lxml/6.2.1/) | `lxml.etree.QName` | [lxml-qname](ports/xml-names/lxml/) | BSD-3-Clause |

### Interactive Python and developer workflows

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Split an interactive input line into command parts | [ipython 9.19.1](https://pypi.org/project/ipython/9.19.1/) | `IPython.core.splitinput.split_user_input` | [ipython-split-input](ports/interactive-input/ipython/) | BSD-3-Clause |
| Validate and clamp integer slider intervals | [ipywidgets 8.1.9](https://pypi.org/project/ipywidgets/8.1.9/) | `ipywidgets.IntRangeSlider.value` | [ipywidgets-range](ports/widget-values/ipywidgets/) | BSD-3-Clause |
| Split notebook text into version-control-friendly lines | [nbformat 5.11.1](https://pypi.org/project/nbformat/5.11.1/) | `nbformat.v4.rwbase.split_lines` | [nbformat-split-lines](ports/notebook-serialization/nbformat/) | BSD-3-Clause |
| Strip ANSI control sequences from captured output | [nbconvert 7.17.2](https://pypi.org/project/nbconvert/7.17.2/) | `nbconvert.filters.ansi.strip_ansi` | [nbconvert-strip-ansi](ports/notebook-display/nbconvert/) | BSD-3-Clause |
| Merge nested configuration sections | [traitlets 5.16.1](https://pypi.org/project/traitlets/5.16.1/) | `traitlets.config.Config.merge` | [traitlets-config](ports/notebook-configuration/traitlets/) | BSD-3-Clause |
| Format elapsed or remaining seconds for progress displays | [tqdm 4.70.1](https://pypi.org/project/tqdm/4.70.1/) | `tqdm.tqdm.format_interval` | [tqdm-interval](ports/progress-timing/tqdm/) | MPL-2.0 AND MIT |
| Test versions against Poetry caret requirements | [poetry-core 2.5.0](https://pypi.org/project/poetry-core/2.5.0/) | `poetry.core.constraints.version.parse_constraint` | [poetry-caret](ports/dependency-constraints/poetry-core/) | MIT |

### Structured documents and configuration

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Read YAML documents with string-valued scalars | [PyYAML 6.0.4](https://pypi.org/project/PyYAML/6.0.4/) | `yaml.load_all with BaseLoader` | [pyyaml-base-load](ports/yaml-documents/pyyaml/) | MIT |
| Convert XML elements, attributes and text to JSON | [xmltodict 1.0.4](https://pypi.org/project/xmltodict/1.0.4/) | `xmltodict.parse` | [xmltodict-elements](ports/xml-mappings/xmltodict/) | MIT |
| Merge nested mappings and concatenate JSON lists | [deepmerge 4.0.1](https://pypi.org/project/deepmerge/4.0.1/) | `deepmerge.always_merger.merge` | [deepmerge-always](ports/json-merge/deepmerge/) | MIT |
| Resolve explicit keys and array indices in JSON | [glom 25.12.0](https://pypi.org/project/glom/25.12.0/) | `glom.glom with glom.Path` | [glom-path](ports/object-traversal/glom/) | BSD-3-Clause |

### HTTP and connection metadata

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Parse request quotas and throttle periods | [djangorestframework 3.18.3](https://pypi.org/project/djangorestframework/3.18.3/) | `SimpleRateThrottle.parse_rate` | [drf-throttle-rate](ports/request-throttling/djangorestframework/) | BSD-3-Clause |
| Decode WebSocket closing status and reason | [websockets 17.4](https://pypi.org/project/websockets/17.4/) | `websockets.frames.Close.parse` | [websockets-close](ports/connection-metadata/websockets/) | BSD-3-Clause |
| Decode query fields and comma-separated values | [falcon 4.4.0](https://pypi.org/project/falcon/4.4.0/) | `falcon.uri.parse_query_string` | [falcon-query](ports/http-query-parsing/falcon/) | Apache-2.0 |
| Replace a URL path suffix | [yarl 1.25.1](https://pypi.org/project/yarl/1.25.1/) | `yarl.URL.with_suffix` | [yarl-path-suffix](ports/url-path-editing/yarl/) | Apache-2.0 |
| Resolve HTTP byte ranges against a resource length | [bottle 0.13.5](https://pypi.org/project/bottle/0.13.5/) | `bottle.parse_range_header` | [bottle-byte-ranges](ports/download-ranges/bottle/) | MIT |

### Calendars and time zones

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Encode signed durations for iCalendar | [icalendar 7.3.2](https://pypi.org/project/icalendar/7.3.2/) | `icalendar.vDuration.to_ical` | [icalendar-duration](ports/calendar-durations/icalendar/) | BSD-2-Clause |
| Match a clock minute against a five-field cron schedule | [croniter 7.0.0](https://pypi.org/project/croniter/7.0.0/) | `croniter.match` | [croniter-match](ports/cron-schedules/croniter/) | MIT |
| Find the nth weekday of a month | [workalendar 17.0.0](https://pypi.org/project/workalendar/17.0.0/) | `workalendar.core.Calendar.get_nth_weekday_in_month` | [workalendar-weekday](ports/month-rules/workalendar/) | MIT |
| Convert a UTC instant to a local clock and offset | [pytz 2026.6](https://pypi.org/project/pytz/2026.6/) | `pytz.timezone with datetime.astimezone` | [pytz-local-clock](ports/timezone-conversion/pytz/) | MIT |

### Page layout, images and MIDI

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Convert page measurements into typographic points | [reportlab 5.1.2](https://pypi.org/project/reportlab/5.1.2/) | `reportlab.lib.units.toLength` | [reportlab-length](ports/page-measurements/reportlab/) | BSD-3-Clause |
| Apply a sequence of PDF coordinate transforms | [pypdf 7.2.0](https://pypi.org/project/pypdf/7.2.0/) | `pypdf.Transformation.apply_on` | [pypdf-transform](ports/pdf-coordinates/pypdf/) | BSD-3-Clause |
| Convert text into WordprocessingML run content | [python-docx 1.2.0](https://pypi.org/project/python-docx/1.2.0/) | `docx.text.run.Run.text` | [docx-run-content](ports/wordprocessing-text/python-docx/) | MIT |
| Find tight bounds of a cubic Bézier segment | [fonttools 4.69.1](https://pypi.org/project/fonttools/4.69.1/) | `fontTools.misc.bezierTools.calcCubicBounds` | [fonttools-curve-bounds](ports/font-geometry/fonttools/) | MIT |
| Reorder named image axes and insert singleton axes | [tifffile 2026.11.26](https://pypi.org/project/tifffile/2026.11.26/) | `tifffile.transpose_axes` | [tifffile-transpose](ports/image-axis-layout/tifffile/) | BSD-3-Clause |
| Convert MIDI delta ticks into elapsed seconds | [mido 1.3.3](https://pypi.org/project/mido/1.3.3/) | `mido.tick2second` | [mido-tick-timing](ports/midi-timing/mido/) | MIT |

### Parsing, tables and trees

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Parse balanced parenthesized lists of words | [pyparsing 3.3.3](https://pypi.org/project/pyparsing/3.3.3/) | `pyparsing.nested_expr` | [pyparsing-nested](ports/nested-expressions/pyparsing/) | MIT |
| Transpose rectangular datasets including header labels | [tablib 3.10.0](https://pypi.org/project/tablib/3.10.0/) | `tablib.Dataset.transpose` | [tablib-transpose](ports/tabular-layout/tablib/) | MIT |
| Select an ordered range including duplicate values | [sortedcontainers 2.4.0](https://pypi.org/project/sortedcontainers/2.4.0/) | `sortedcontainers.SortedList.irange` | [sortedcontainers-irange](ports/sorted-ranges/sortedcontainers/) | Apache-2.0 |
| Trace a tree path through its common ancestor | [anytree 2.13.0](https://pypi.org/project/anytree/2.13.0/) | `anytree.Walker.walk` | [anytree-walk](ports/tree-navigation/anytree/) | Apache-2.0 |

### Development, packaging and terminal tools

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Convert configuration values to booleans | [attrs 26.1.0](https://pypi.org/project/attrs/26.1.0/) | `attrs.converters.to_bool` | [attrs-boolean](ports/configuration-values/attrs/) | MIT |
| Resolve default Unix application directories | [platformdirs 4.14.9](https://pypi.org/project/platformdirs/4.14.9/) | `platformdirs.unix.Unix` | [platformdirs-user-paths](ports/application-directories/platformdirs/) | MIT |
| Discover regular Python packages from a file listing | [setuptools 84.2.1](https://pypi.org/project/setuptools/84.2.1/) | `setuptools.find_packages` | [setuptools-packages](ports/package-discovery/setuptools/) | MIT |
| Compute a wheel RECORD digest and byte length | [wheel 0.48.0](https://pypi.org/project/wheel/0.48.0/) | `wheel.wheelfile.WheelFile.writestr` | [wheel-record-hash](ports/wheel-metadata/wheel/) | MIT |
| Resolve links between documentation pages | [mkdocs 1.6.1](https://pypi.org/project/mkdocs/1.6.1/) | `mkdocs.utils.get_relative_url` | [mkdocs-relative-url](ports/documentation-links/mkdocs/) | BSD-2-Clause |
| Locate a text cursor by Unicode character offset | [prompt-toolkit 3.0.53](https://pypi.org/project/prompt-toolkit/3.0.53/) | `prompt_toolkit.document.Document.translate_index_to_position` | [prompt-toolkit-position](ports/editor-coordinates/prompt-toolkit/) | BSD-3-Clause |
| Format terminal text with RGB colors | [termcolor 3.3.0](https://pypi.org/project/termcolor/3.3.0/) | `termcolor.colored` | [termcolor-rgb](ports/terminal-colors/termcolor/) | MIT |
| Quote Graphviz DOT identifiers | [graphviz 0.21](https://pypi.org/project/graphviz/0.21/) | `graphviz.quoting.quote` | [graphviz-dot-id](ports/graph-labels/graphviz/) | MIT |

### Document metadata, databases and messaging

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Read JSON front matter and document text | [python-frontmatter 1.3.0](https://pypi.org/project/python-frontmatter/1.3.0/) | `frontmatter.parse with JSONHandler` | [frontmatter-json](ports/document-metadata/python-frontmatter/) | MIT |
| Find documents by a nested string field | [tinydb 4.9.0](https://pypi.org/project/tinydb/4.9.0/) | `tinydb.table.Table.search and Query` | [tinydb-field-search](ports/document-queries/tinydb/) | MIT |
| Decode a MongoDB ObjectId | [pymongo 4.20.2](https://pypi.org/project/pymongo/4.20.2/) | `bson.ObjectId.generation_time and binary` | [pymongo-objectid](ports/database-identifiers/pymongo/) | Apache-2.0 |
| Hash Kafka message keys for partitioning | [kafka-python 3.0.13](https://pypi.org/project/kafka-python/3.0.13/) | `kafka.partitioner.default.murmur2` | [kafka-key-hash](ports/message-partitioning/kafka-python/) | Apache-2.0 |
| Size multipart upload chunks | [s3transfer 0.19.3](https://pypi.org/project/s3transfer/0.19.3/) | `s3transfer.utils.ChunksizeAdjuster.adjust_chunksize` | [s3transfer-chunks](ports/multipart-uploads/s3transfer/) | Apache-2.0 |

### Text, colors and publishing

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Tokenize search text into character n-grams | [Whoosh 2.7.4](https://pypi.org/project/Whoosh/2.7.4/) | `whoosh.analysis.NgramTokenizer` | [whoosh-ngrams](ports/search-tokenization/whoosh/) | BSD-2-Clause |
| Normalize curly quotes and line breaks | [ftfy 6.3.1](https://pypi.org/project/ftfy/6.3.1/) | `ftfy.fixes.uncurl_quotes and fix_line_breaks` | [ftfy-typography](ports/unicode-cleanup/ftfy/) | Apache-2.0 |
| Format integer English ordinals | [inflect 7.6.0](https://pypi.org/project/inflect/7.6.0/) | `inflect.engine.ordinal` | [inflect-ordinal](ports/english-ordinals/inflect/) | MIT |
| Count word frequencies with canonical capitalization | [wordcloud 1.9.6](https://pypi.org/project/wordcloud/1.9.6/) | `wordcloud.tokenization.process_tokens` | [wordcloud-frequencies](ports/word-frequencies/wordcloud/) | MIT |
| Measure terminal cell widths per Unicode scalar | [wcwidth 0.9.5](https://pypi.org/project/wcwidth/0.9.5/) | `wcwidth.wcwidth` | [wcwidth-codepoints](ports/terminal-cell-width/wcwidth/) | MIT |
| Look up named CSS3 colors | [webcolors 25.10.0](https://pypi.org/project/webcolors/25.10.0/) | `webcolors.name_to_hex and hex_to_rgb` | [webcolors-css3](ports/css-color-names/webcolors/) | BSD-3-Clause |
| Calculate the EAN-13 check digit | [python-barcode 0.16.1](https://pypi.org/project/python-barcode/0.16.1/) | `barcode.EAN13.get_fullcode` | [barcode-ean13](ports/retail-barcodes/python-barcode/) | MIT |
| Convert PowerPoint shape and font measurements | [python-pptx 1.0.2](https://pypi.org/project/python-pptx/1.0.2/) | `pptx.util.Emu` | [pptx-length](ports/presentation-units/python-pptx/) | MIT |
| Sort filenames by embedded integer values | [natsort 8.4.0](https://pypi.org/project/natsort/8.4.0/) | `natsort.natsorted` | [natsort-integers](ports/natural-sorting/natsort/) | MIT |

### Coordinates, statistics and evaluation

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Encode map tile coordinates as a quadkey | [mercantile 1.2.1](https://pypi.org/project/mercantile/1.2.1/) | `mercantile.quadkey` | [mercantile-quadkey](ports/map-tile-keys/mercantile/) | BSD-3-Clause |
| Transform points with a two-dimensional affine matrix | [affine 3.0.1](https://pypi.org/project/affine/3.0.1/) | `affine.Affine.__matmul__` | [affine-transform](ports/affine-coordinates/affine/) | BSD-3-Clause |
| Convert Cartesian coordinates to spherical coordinates | [astropy 8.0.3](https://pypi.org/project/astropy/8.0.3/) | `astropy.coordinates.cartesian_to_spherical` | [astropy-spherical](ports/astronomical-coordinates/astropy/) | BSD-3-Clause |
| Build treatment contrast matrices | [patsy 1.0.3](https://pypi.org/project/patsy/1.0.3/) | `patsy.contrasts.Treatment.code_without_intercept` | [patsy-treatment](ports/statistical-contrasts/patsy/) | BSD-2-Clause |
| Encode MultiDiscrete actions as one-hot vectors | [gymnasium 1.4.0](https://pypi.org/project/gymnasium/1.4.0/) | `gymnasium.spaces.utils.flatten` | [gymnasium-multidiscrete](ports/reinforcement-learning-spaces/gymnasium/) | MIT |
| Score summaries with ROUGE-L | [rouge-score 0.1.2](https://pypi.org/project/rouge-score/0.1.2/) | `rouge_score.rouge_scorer.RougeScorer.score` | [rouge-l-score](ports/summary-evaluation/rouge-score/) | Apache-2.0 |
| Calculate word error rate | [jiwer 4.0.0](https://pypi.org/project/jiwer/4.0.0/) | `jiwer.wer` | [jiwer-word-error](ports/speech-evaluation/jiwer/) | Apache-2.0 |
| Measure graph partition modularity | [python-louvain 0.16](https://pypi.org/project/python-louvain/0.16/) | `community.modularity` | [louvain-modularity](ports/community-analysis/python-louvain/) | BSD-3-Clause |

### Configuration, plugins and package discovery

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Compare string-valued configuration maps | [deepdiff 9.2.1](https://pypi.org/project/deepdiff/9.2.1/) | `deepdiff.DeepDiff` | [deepdiff-string-map](ports/configuration-differences/deepdiff/) | MIT |
| Order synchronous plugin hook calls | [pluggy 1.7.0](https://pypi.org/project/pluggy/1.7.0/) | `pluggy.PluginManager.hook` | [pluggy-hook-order](ports/plugin-dispatch/pluggy/) | MIT |
| Build pip project-index locations | [pip 26.3](https://pypi.org/project/pip/26.3/) | `pip._internal.models.search_scope.SearchScope.get_index_urls_locations` | [pip-index-locations](ports/package-index-urls/pip/) | MIT |
| Parse delimited configuration lists | [python-decouple 3.8](https://pypi.org/project/python-decouple/3.8/) | `decouple.Csv` | [decouple-csv](ports/configuration-lists/python-decouple/) | MIT |
| Match basename ignore rules against file paths | [pathspec 1.1.1](https://pypi.org/project/pathspec/1.1.1/) | `pathspec.PathSpec.from_lines and match_file` | [pathspec-ignore](ports/ignore-patterns/pathspec/) | MPL-2.0 |

### Record processing and SQL queries

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Read newline-delimited JSON records | [jsonlines 4.0.0](https://pypi.org/project/jsonlines/4.0.0/) | `jsonlines.Reader.iter` | [jsonlines-read](ports/newline-delimited-json/jsonlines/) | BSD-3-Clause |
| Collect JSON values at an ijson prefix | [ijson 3.6.0](https://pypi.org/project/ijson/3.6.0/) | `ijson.items` | [ijson-items](ports/json-item-selection/ijson/) | BSD-3-Clause AND ISC |
| Resolve dotted paths in configuration trees | [omegaconf 2.4.0](https://pypi.org/project/omegaconf/2.4.0/) | `omegaconf.OmegaConf.select` | [omegaconf-select](ports/configuration-selection/omegaconf/) | BSD-3-Clause |
| Extract names from a quoted SQL identifier | [sqlparse 0.6.1](https://pypi.org/project/sqlparse/0.6.1/) | `sqlparse.sql.Identifier.get_real_name, get_parent_name and get_alias` | [sqlparse-identifier](ports/sql-identifiers/sqlparse/) | BSD-3-Clause |
| Filter and order rows by a membership query | [peewee 4.5.3](https://pypi.org/project/peewee/4.5.3/) | `peewee.Model.select, Field.in_ and order_by` | [peewee-membership](ports/relational-filtering/peewee/) | MIT |

### Protocol encoding, calendars and storage

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Calculate heuristic HTTP cache expiration | [CacheControl 0.15.0](https://pypi.org/project/CacheControl/0.15.0/) | `cachecontrol.heuristics.LastModified.update_headers` | [cachecontrol-expiry](ports/http-cache-freshness/cachecontrol/) | Apache-2.0 |
| Encode HPACK prefix integers | [hpack 4.2.0](https://pypi.org/project/hpack/4.2.0/) | `hpack.hpack.encode_integer` | [hpack-integer](ports/header-integer-encoding/hpack/) | MIT |
| Serialize HTTP/2 SETTINGS frames | [hyperframe 6.1.0](https://pypi.org/project/hyperframe/6.1.0/) | `hyperframe.frame.SettingsFrame.serialize` | [hyperframe-settings](ports/http2-settings/hyperframe/) | MIT |
| Find the first and last date of a calendar period | [pendulum 3.3.0](https://pypi.org/project/pendulum/3.3.0/) | `pendulum.Date.first_of and last_of` | [pendulum-period](ports/calendar-boundaries/pendulum/) | MIT |
| Offset a date by working days | [holidays 0.109](https://pypi.org/project/holidays/0.109/) | `holidays.HolidayBase.get_nth_working_day` | [holidays-working-day](ports/business-calendars/holidays/) | MIT |
| Parse decimal and binary storage sizes | [humanfriendly 10.0](https://pypi.org/project/humanfriendly/10.0/) | `humanfriendly.parse_size` | [humanfriendly-bytes](ports/storage-units/humanfriendly/) | MIT |

### Language, search and media

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Spell English cardinal integers | [num2words 0.5.14](https://pypi.org/project/num2words/0.5.14/) | `num2words.num2words` | [num2words-english](ports/number-spelling/num2words/) | LGPL-2.1-or-later |
| Generate unique Markdown heading anchors | [Markdown 3.11.4](https://pypi.org/project/Markdown/3.11.4/) | `markdown.extensions.toc.slugify and unique` | [markdown-heading-ids](ports/document-anchors/markdown/) | BSD-3-Clause |
| Score fuzzy string similarity | [fuzzywuzzy 0.18.0](https://pypi.org/project/fuzzywuzzy/0.18.0/) | `fuzzywuzzy.fuzz.ratio` | [fuzzywuzzy-ratio](ports/approximate-string-matching/fuzzywuzzy/) | GPL-2.0-only |
| Score tokenized documents with BM25 Okapi | [rank-bm25 0.2.2](https://pypi.org/project/rank-bm25/0.2.2/) | `rank_bm25.BM25Okapi.get_scores` | [bm25-okapi](ports/document-ranking/rank-bm25/) | Apache-2.0 |
| Convert MIDI pitches to names and frequencies | [pretty-midi 0.2.11.post0](https://pypi.org/project/pretty-midi/0.2.11.post0/) | `pretty_midi.note_number_to_name and note_number_to_hz` | [pretty-midi-pitch](ports/musical-pitch/pretty-midi/) | MIT |
| Decode nonlinear sRGB to linear light | [colour-science 0.4.7](https://pypi.org/project/colour-science/0.4.7/) | `colour.models.eotf_sRGB` | [colour-srgb-linear](ports/color-transfer-functions/colour-science/) | BSD-3-Clause |

### Measurements, arrays and simulation

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Convert absolute temperatures between units | [Pint 0.26.2](https://pypi.org/project/Pint/0.26.2/) | `pint.Quantity.to` | [pint-temperature](ports/temperature-units/pint/) | BSD-3-Clause |
| Propagate uncertainty through a linear combination | [uncertainties 3.2.3](https://pypi.org/project/uncertainties/3.2.3/) | `uncertainties.ufloat, nominal_value and std_dev` | [uncertainties-linear](ports/uncertainty-propagation/uncertainties/) | BSD-3-Clause |
| Estimate a Kaplan–Meier survival curve | [lifelines 0.30.3](https://pypi.org/project/lifelines/0.30.3/) | `lifelines.KaplanMeierFitter.fit` | [lifelines-km](ports/survival-analysis/lifelines/) | MIT |
| Apply a DICOM modality rescale | [pydicom 3.0.2](https://pypi.org/project/pydicom/3.0.2/) | `pydicom.pixels.apply_rescale` | [pydicom-rescale](ports/image-intensity-scaling/pydicom/) | MIT |
| Encode Zarr array chunk keys | [zarr 3.4.2](https://pypi.org/project/zarr/3.4.2/) | `zarr.core.chunk_key_encodings.DefaultChunkKeyEncoding and V2ChunkKeyEncoding` | [zarr-chunk-keys](ports/chunk-key-encoding/zarr/) | MIT |
| Measure areas of 3D mesh triangles | [trimesh 5.2.2](https://pypi.org/project/trimesh/5.2.2/) | `trimesh.triangles.area` | [trimesh-triangle-area](ports/mesh-measurement/trimesh/) | MIT |
| Sample points on a cubic Bézier curve | [svgpathtools 1.8.0](https://pypi.org/project/svgpathtools/1.8.0/) | `svgpathtools.CubicBezier.point` | [svgpathtools-cubic](ports/bezier-sampling/svgpathtools/) | MIT |
| Simulate a first-come-first-served resource | [simpy 4.1.2](https://pypi.org/project/simpy/4.1.2/) | `simpy.Resource.request and Environment.timeout` | [simpy-resource](ports/queue-simulation/simpy/) | MIT |

### Scheduling, validation and resource APIs

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Compute the next interval trigger time | [APScheduler 3.11.3](https://pypi.org/project/APScheduler/3.11.3/) | `apscheduler.triggers.interval.IntervalTrigger.get_next_fire_time` | [apscheduler-interval](ports/interval-scheduling/apscheduler/) | MIT |
| Validate records against integer field rules | [Cerberus 1.3.8](https://pypi.org/project/Cerberus/1.3.8/) | `cerberus.Validator.validate` | [cerberus-integer-schema](ports/record-constraints/cerberus/) | ISC |
| Quote a TOML basic string | [tomlkit 0.15.3](https://pypi.org/project/tomlkit/0.15.3/) | `tomlkit.string and String.as_string` | [tomlkit-basic-string](ports/toml-string-formatting/tomlkit/) | MIT |
| Expand Google API resource names | [google-api-core 2.44.0](https://pypi.org/project/google-api-core/2.44.0/) | `google.api_core.path_template.expand` | [google-resource-path](ports/cloud-resource-names/google-api-core/) | Apache-2.0 |
| Serialize multipart text fields | [requests-toolbelt 1.0.0](https://pypi.org/project/requests-toolbelt/1.0.0/) | `requests_toolbelt.multipart.encoder.MultipartEncoder.to_string` | [toolbelt-multipart](ports/multipart-form-encoding/requests-toolbelt/) | Apache-2.0 |

### Protocols and binary representation

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Calculate HTTP/2 receive-window updates | [h2 4.4.1](https://pypi.org/project/h2/4.4.1/) | `h2.windows.WindowManager` | [h2-window-updates](ports/http2-flow-control/h2/) | MIT |
| Encode AMQP delivery acknowledgments | [pika 1.5.0](https://pypi.org/project/pika/1.5.0/) | `pika.spec.Basic.Ack.encode` | [pika-basic-ack](ports/amqp-delivery-acknowledgment/pika/) | BSD-3-Clause |
| Encode MessagePack scalars and arrays | [msgpack 1.2.4](https://pypi.org/project/msgpack/1.2.4/) | `msgpack.packb` | [msgpack-pack](ports/messagepack-encoding/msgpack/) | Apache-2.0 |
| Encode a typed Avro binary record | [avro 1.12.2](https://pypi.org/project/avro/1.12.2/) | `avro.io.DatumWriter.write` | [avro-record](ports/avro-binary-records/avro/) | Apache-2.0 |
| Pack signed and unsigned integer bit fields | [bitstring 5.0.0](https://pypi.org/project/bitstring/5.0.0/) | `bitstring.pack` | [bitstring-pack](ports/bit-field-packing/bitstring/) | MIT |
| Encode byte payloads with Base58Check | [base58 2.1.1](https://pypi.org/project/base58/2.1.1/) | `base58.b58encode_check` | [base58-check](ports/base58check-encoding/base58/) | MIT |

### Text, trees and language evaluation

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Transliterate Unicode text to ASCII | [Unidecode 1.4.0](https://pypi.org/project/Unidecode/1.4.0/) | `unidecode.unidecode` | [unidecode-ascii](ports/text-transliteration/unidecode/) | GPL-2.0-or-later |
| Render an ASCII table with a heading row | [terminaltables 3.1.10](https://pypi.org/project/terminaltables/3.1.10/) | `terminaltables.AsciiTable.table` | [terminaltables-ascii](ports/terminal-table-layout/terminaltables/) | MIT |
| Enumerate paths from a tree root to its leaves | [treelib 1.8.0](https://pypi.org/project/treelib/1.8.0/) | `treelib.Tree.paths_to_leaves` | [treelib-leaf-paths](ports/hierarchy-paths/treelib/) | Apache-2.0 |
| Score a translation with sentence BLEU | [sacrebleu 2.6.0](https://pypi.org/project/sacrebleu/2.6.0/) | `sacrebleu.sentence_bleu` | [sacrebleu-sentence](ports/translation-evaluation/sacrebleu/) | Apache-2.0 |
| Extract labeled spans from BIO and IOBES sequences | [seqeval 1.2.2](https://pypi.org/project/seqeval/1.2.2/) | `seqeval.metrics.sequence_labeling.get_entities` | [seqeval-entities](ports/sequence-labeling/seqeval/) | MIT |
| Extract a rhyme suffix and stress pattern | [pronouncing 0.3.0](https://pypi.org/project/pronouncing/0.3.0/) | `pronouncing.rhyming_part and stresses` | [pronouncing-rhyme](ports/phonetic-rhymes/pronouncing/) | MIT |

### Geographic encoding, sequences and media

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Encode geographic cells and recover their bounds | [geohash2 1.1](https://pypi.org/project/geohash2/1.1/) | `geohash2.encode and decode_exactly` | [geohash2-cell](ports/geographic-cell-encoding/geohash2/) | AGPL-3.0-or-later |
| Encode a geographic route as a polyline | [polyline 2.0.5](https://pypi.org/project/polyline/2.0.5/) | `polyline.encode` | [polyline-encode](ports/route-encoding/polyline/) | MIT |
| Pad and truncate variable-length integer sequences | [keras 3.15.1](https://pypi.org/project/keras/3.15.1/) | `keras.utils.pad_sequences` | [keras-pad-sequences](ports/sequence-padding/keras/) | Apache-2.0 |
| Quantize normalized floating-point image samples | [imageio 2.38.2](https://pypi.org/project/imageio/2.38.2/) | `imageio.core.util.image_as_uint` | [imageio-quantize](ports/image-quantization/imageio/) | BSD-2-Clause |
| Count interval classes in a chord | [music21 10.5.2](https://pypi.org/project/music21/10.5.2/) | `music21.chord.Chord.intervalVector` | [music21-interval-vector](ports/chord-analysis/music21/) | BSD-3-Clause |

### Numerical analysis and time series

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Estimate normalized sample autocorrelation | [emcee 3.1.6](https://pypi.org/project/emcee/3.1.6/) | `emcee.autocorr.function_1d` | [emcee-autocorrelation](ports/autocorrelation-estimation/emcee/) | MIT |
| Filter scalar measurements with a Kalman model | [filterpy 2.0.0](https://pypi.org/project/filterpy/2.0.0/) | `filterpy.kalman.predict and update` | [filterpy-kalman](ports/kalman-filtering/filterpy/) | MIT |
| Evaluate triangular fuzzy membership | [scikit-fuzzy 0.5.0](https://pypi.org/project/scikit-fuzzy/0.5.0/) | `skfuzzy.trimf` | [skfuzzy-triangle](ports/fuzzy-membership/scikit-fuzzy/) | BSD-3-Clause |
| Align scalar time series with dynamic time warping | [tslearn 0.10.0](https://pypi.org/project/tslearn/0.10.0/) | `tslearn.metrics.dtw` | [tslearn-dtw](ports/time-series-alignment/tslearn/) | BSD-2-Clause |
| Evaluate an area-normalized Gaussian line shape | [lmfit 1.3.4](https://pypi.org/project/lmfit/1.3.4/) | `lmfit.lineshapes.gaussian` | [lmfit-gaussian](ports/spectral-line-shapes/lmfit/) | BSD-3-Clause |

### Records, workflows and Git objects

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Group records by a string field | [pydash 8.1.0](https://pypi.org/project/pydash/8.1.0/) | `pydash.group_by` | [pydash-group](ports/record-grouping/pydash/) | MIT |
| Resolve a workflow date to its ISO week interval | [luigi 3.8.1](https://pypi.org/project/luigi/3.8.1/) | `luigi.date_interval.Week.from_date` | [luigi-iso-week](ports/workflow-date-intervals/luigi/) | Apache-2.0 |
| Compute the Git identifier of a blob | [dulwich 1.2.22](https://pypi.org/project/dulwich/1.2.22/) | `dulwich.objects.Blob.from_string and Blob.id` | [dulwich-blob-id](ports/git-object-identifiers/dulwich/) | Apache-2.0 OR GPL-2.0-or-later |

### Developer tools and structured data

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Parse Python interpreter selectors | [virtualenv 20.30.0](https://pypi.org/project/virtualenv/20.30.0/) | `virtualenv.discovery.py_spec.PythonSpec.from_string_spec` | [virtualenv-interpreter-spec](ports/interpreter-discovery/virtualenv/) | MIT |
| Split a Python entry point into its components | [importlib-metadata 10.2.0](https://pypi.org/project/importlib-metadata/10.2.0/) | `importlib_metadata.EntryPoint.module, attr and extras` | [entrypoint-components](ports/plugin-entry-points/importlib-metadata/) | Apache-2.0 |
| Bump semantic versions | [semver 3.2.0](https://pypi.org/project/semver/3.2.0/) | `semver.Version.bump_major, bump_minor and bump_patch` | [semver-bump](ports/version-increments/semver/) | BSD-3-Clause |
| Extract file-level mypy directives with line numbers | [mypy 2.4.1](https://pypi.org/project/mypy/2.4.1/) | `mypy.util.get_mypy_comments` | [mypy-file-directives](ports/type-checker-configuration/mypy/) | MIT |
| Parse per-file lint exclusions | [flake8 7.5.0](https://pypi.org/project/flake8/7.5.0/) | `flake8.utils.parse_files_to_codes_mapping` | [flake8-file-codes](ports/lint-configuration/flake8/) | MIT |
| Read sectioned INI configuration | [iniconfig 2.3.1](https://pypi.org/project/iniconfig/2.3.1/) | `iniconfig.IniConfig` | [iniconfig-sections](ports/ini-configuration/iniconfig/) | MIT |
| Compute changes between string maps | [dictdiffer 0.10.0](https://pypi.org/project/dictdiffer/0.10.0/) | `dictdiffer.diff` | [dictdiffer-map-operations](ports/mapping-deltas/dictdiffer/) | MIT |
| Find JSON values by a segment pattern | [dpath 2.2.0](https://pypi.org/project/dpath/2.2.0/) | `dpath.search` | [dpath-search](ports/document-path-matching/dpath/) | MIT |
| Clamp numerical settings to optional bounds | [voluptuous 0.16.0](https://pypi.org/project/voluptuous/0.16.0/) | `voluptuous.Clamp` | [voluptuous-clamp](ports/schema-coercion/voluptuous/) | BSD-3-Clause |
| Structure pairs as typed integer tuples | [cattrs 26.2.1](https://pypi.org/project/cattrs/26.2.1/) | `cattrs.structure` | [cattrs-typed-pairs](ports/typed-data-conversion/cattrs/) | MIT |

### Networking, events and caching

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Encode a chunked HTTP/1.1 response | [h11 0.16.0](https://pypi.org/project/h11/0.16.0/) | `h11.Connection.send` | [h11-chunked-response](ports/http-response-framing/h11/) | MIT |
| Split HTTP URLs into transport components | [httpcore 1.0.9](https://pypi.org/project/httpcore/1.0.9/) | `httpcore.URL` | [httpcore-url-parts](ports/http-targets/httpcore/) | BSD-3-Clause |
| Resolve a single HTTP byte range | [WebOb 1.8.11](https://pypi.org/project/WebOb/1.8.11/) | `webob.byterange.Range.content_range` | [webob-content-range](ports/http-content-ranges/webob/) | MIT |
| Parse textual rate limits and their durations | [limits 5.8.0](https://pypi.org/project/limits/5.8.0/) | `limits.util.parse_many` | [limits-rate-spec](ports/rate-limit-configuration/limits/) | MIT |
| Generate capped exponential retry intervals | [backoff 2.2.1](https://pypi.org/project/backoff/2.2.1/) | `backoff.expo` | [backoff-exponential](ports/retry-intervals/backoff/) | MIT |
| Select subscribers for a named sender | [blinker 1.9.0](https://pypi.org/project/blinker/1.9.0/) | `blinker.Signal.receivers_for` | [blinker-subscribers](ports/signal-dispatch/blinker/) | MIT |
| Calculate an AWS Glacier SHA-256 tree hash | [botocore 1.44.16](https://pypi.org/project/botocore/1.44.16/) | `botocore.utils.calculate_tree_hash` | [botocore-tree-hash](ports/multipart-integrity/botocore/) | Apache-2.0 |
| Replay bounded deque operations | [diskcache 5.6.3](https://pypi.org/project/diskcache/5.6.3/) | `diskcache.Deque` | [diskcache-deque](ports/bounded-queues/diskcache/) | Apache-2.0 |
| Encode absolute DNS names without compression | [dnspython 2.9.2](https://pypi.org/project/dnspython/2.9.2/) | `dns.name.from_text and Name.to_wire` | [dns-wire-name](ports/dns-name-encoding/dnspython/) | ISC |
| Resolve WHATWG encoding labels | [webencodings 0.6.1](https://pypi.org/project/webencodings/0.6.1/) | `webencodings.lookup` | [webencodings-label](ports/encoding-labels/webencodings/) | BSD-3-Clause |

### File formats and binary codecs

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Convert an Excel serial date to a timestamp | [xlrd 2.0.2](https://pypi.org/project/xlrd/2.0.2/) | `xlrd.xldate.xldate_as_datetime` | [xlrd-serial-date](ports/spreadsheet-dates/xlrd/) | BSD-3-Clause |
| Format an Excel A1 cell address | [xlwt 1.3.0](https://pypi.org/project/xlwt/1.3.0/) | `xlwt.Utils.rowcol_to_cell` | [xlwt-cell-address](ports/spreadsheet-addresses/xlwt/) | LGPL-2.1-or-later |
| Extract plain text from OpenDocument paragraph runs | [odfpy 1.4.1](https://pypi.org/project/odfpy/1.4.1/) | `odf.teletype.extractText` | [odfpy-paragraph-text](ports/document-text/odfpy/) | GPL-2.0-or-later |
| Encode canonical CBOR bytes | [cbor2 5.9.0](https://pypi.org/project/cbor2/5.9.0/) | `cbor2.dumps` | [cbor2-canonical-bytes](ports/binary-serialization/cbor2/) | MIT |
| Encode sorted bencode dictionaries | [bencodepy 0.9.5](https://pypi.org/project/bencodepy/0.9.5/) | `bencodepy.encode` | [bencodepy-encode](ports/binary-serialization/bencodepy/) | GPL-2.0-only |
| Encode a length-prefixed UTF-8 string array | [construct 2.10.70](https://pypi.org/project/construct/2.10.70/) | `construct.PrefixedArray` | [construct-prefixed-strings](ports/binary-layout/construct/) | MIT |
| Encode an ASN.1 object identifier in DER | [pyasn1 0.6.5](https://pypi.org/project/pyasn1/0.6.5/) | `pyasn1.codec.der.encoder.encode` | [pyasn1-der-oid](ports/asn1-encoding/pyasn1/) | BSD-2-Clause |
| Compute CRC-16 and CRC-32 checksums | [crccheck 1.3.1](https://pypi.org/project/crccheck/1.3.1/) | `crccheck.crc` | [crccheck-checksum](ports/checksums/crccheck/) | MIT |
| Read dimensions from PNG and GIF headers | [imagesize 2.0.1](https://pypi.org/project/imagesize/2.0.1/) | `imagesize.get` | [imagesize-header-dimensions](ports/image-metadata/imagesize/) | MIT |
| Encode an EXIF UserComment payload | [piexif 1.1.3](https://pypi.org/project/piexif/1.1.3/) | `piexif.helper.UserComment.dump` | [piexif-user-comment](ports/image-metadata/piexif/) | MIT |

### Documentation and language processing

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Parse Google-style parameter documentation | [docstring-parser 0.18.0](https://pypi.org/project/docstring-parser/0.18.0/) | `docstring_parser.parse` | [docstring-google-args](ports/documentation/docstring-parser/) | MIT |
| Render escaped and raw Mustache variables | [pystache 0.6.8](https://pypi.org/project/pystache/0.6.8/) | `pystache.render` | [pystache-interpolate](ports/template-rendering/pystache/) | MIT |
| Build ASCII word slugs | [python-slugify 9.2.0](https://pypi.org/project/python-slugify/9.2.0/) | `slugify.slugify` | [slugify-ascii-words](ports/text-normalization/python-slugify/) | MIT |
| Apply title casing to lowercase English words | [titlecase 2.4.1](https://pypi.org/project/titlecase/2.4.1/) | `titlecase.titlecase` | [titlecase-words](ports/text-normalization/titlecase/) | MIT |
| Look up an ISO 3166 country name | [pycountry 26.2.16](https://pypi.org/project/pycountry/26.2.16/) | `pycountry.countries.get` | [pycountry-country-name](ports/country-codes/pycountry/) | LGPL-2.1-only |
| Look up an emoji's English shortcode | [emoji 2.16.0](https://pypi.org/project/emoji/2.16.0/) | `emoji.demojize` | [emoji-english-name](ports/unicode-emoji/emoji/) | BSD-3-Clause AND Unicode-3.0 |
| Measure insertion and deletion distance | [rapidfuzz 3.14.6](https://pypi.org/project/rapidfuzz/3.14.6/) | `rapidfuzz.distance.Indel.distance` | [rapidfuzz-indel-distance](ports/string-distance/rapidfuzz/) | MIT |
| Standardize language, script and region tags | [langcodes 3.5.1](https://pypi.org/project/langcodes/3.5.1/) | `langcodes.standardize_tag` | [langcodes-standard-tag](ports/language-tags/langcodes/) | MIT AND Unicode-3.0 |
| Extract Markdown ATX heading levels | [mistletoe 1.6.0](https://pypi.org/project/mistletoe/1.6.0/) | `mistletoe.Document` | [mistletoe-heading-levels](ports/markdown-structure/mistletoe/) | MIT |
| Format subtitle timestamps for SubRip | [pysubs2 1.9.1](https://pypi.org/project/pysubs2/1.9.1/) | `pysubs2.formats.subrip.SubripFormat.ms_to_timestamp` | [pysubs2-srt-time](ports/subtitle-timing/pysubs2/) | MIT |

### Optimization, statistics and machine learning

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Compute stable log-softmax scores | [jax 0.12.1](https://pypi.org/project/jax/0.12.1/) | `jax.nn.log_softmax` | [jax-log-softmax](ports/neural-network-functions/jax/) | Apache-2.0 |
| Compute a sequence of scalar Adam updates | [optax 0.2.9](https://pypi.org/project/optax/0.2.9/) | `optax.adam` | [optax-adam-updates](ports/optimization/optax/) | Apache-2.0 |
| Evaluate a polynomial derivative | [autograd 1.9.1](https://pypi.org/project/autograd/1.9.1/) | `autograd.grad` | [autograd-polynomial-gradient](ports/differentiation/autograd/) | MIT |
| Score a categorical hidden Markov model | [hmmlearn 0.3.3](https://pypi.org/project/hmmlearn/0.3.3/) | `hmmlearn.hmm.CategoricalHMM.score` | [hmmlearn-log-likelihood](ports/hidden-markov-models/hmmlearn/) | BSD-3-Clause |
| Compute time-series change and crossing features | [tsfresh 0.21.2](https://pypi.org/project/tsfresh/0.21.2/) | `tsfresh.feature_extraction.feature_calculators` | [tsfresh-series-features](ports/time-series-features/tsfresh/) | MIT |
| Compute a segment's squared-error cost | [ruptures 1.1.10](https://pypi.org/project/ruptures/1.1.10/) | `ruptures.costs.CostL2.error` | [ruptures-l2-cost](ports/change-point-detection/ruptures/) | BSD-2-Clause |
| Format a matrix of pairwise p-values | [scikit-posthocs 0.18.0](https://pypi.org/project/scikit-posthocs/0.18.0/) | `scikit_posthocs.sign_table` | [posthocs-significance-table](ports/statistical-testing/scikit-posthocs/) | MIT |
| Score an ensemble forecast with CRPS | [properscoring 0.1](https://pypi.org/project/properscoring/0.1/) | `properscoring.crps_ensemble` | [properscoring-ensemble-crps](ports/forecast-evaluation/properscoring/) | Apache-2.0 |
| Score outliers with median absolute deviation | [pyod 3.6.9](https://pypi.org/project/pyod/3.6.9/) | `pyod.models.mad.MAD.fit` | [pyod-mad-scores](ports/outlier-detection/pyod/) | BSD-2-Clause |
| Find frequent itemsets in transactions | [mlxtend 0.25.0](https://pypi.org/project/mlxtend/0.25.0/) | `mlxtend.frequent_patterns.apriori` | [mlxtend-frequent-itemsets](ports/association-rules/mlxtend/) | BSD-3-Clause |

### Geometry, graphics and media

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Convert an axis-angle rotation to a matrix | [pytransform3d 3.18.0](https://pypi.org/project/pytransform3d/3.18.0/) | `pytransform3d.rotations.matrix_from_axis_angle` | [pytransform3d-axis-angle](ports/rotation-geometry/pytransform3d/) | BSD-3-Clause |
| Compute spherical geodesic distance | [geographiclib 2.1](https://pypi.org/project/geographiclib/2.1/) | `geographiclib.geodesic.Geodesic.Inverse` | [geographiclib-spherical-distance](ports/geodesy/geographiclib/) | MIT |
| Determine the UTM zone and latitude band | [utm 0.9.0](https://pypi.org/project/utm/0.9.0/) | `utm.latlon_to_zone_number / latitude_to_zone_letter` | [utm-zone](ports/geodesy/utm/) | MIT |
| Map geographic bounds to a raster window | [rasterio 1.5.2](https://pypi.org/project/rasterio/1.5.2/) | `rasterio.windows.from_bounds` | [rasterio-bounds-window](ports/raster-geography/rasterio/) | BSD-3-Clause |
| Measure CIE76 color differences | [colormath 3.0.0](https://pypi.org/project/colormath/3.0.0/) | `colormath.color_diff_matrix.delta_e_cie1976` | [colormath-delta-e](ports/color-science/colormath/) | BSD-3-Clause |
| Interpolate a piecewise RGBA color ramp | [branca 0.8.2](https://pypi.org/project/branca/0.8.2/) | `branca.colormap.LinearColormap.rgba_bytes_tuple` | [branca-color-ramp](ports/color-scales/branca/) | MIT |
| Serialize an SVG polyline element | [svgwrite 1.4.3](https://pypi.org/project/svgwrite/1.4.3/) | `svgwrite.shapes.Polyline.tostring` | [svgwrite-polyline](ports/vector-graphics/svgwrite/) | MIT |
| Encode MIDI tuning frequencies | [MIDIUtil 1.2.1](https://pypi.org/project/MIDIUtil/1.2.1/) | `midiutil.MidiFile.frequencyTransform` | [midiutil-tuning-bytes](ports/music-tuning/midiutil/) | MIT |
| Encode interleaved signed PCM16 audio | [soundfile 0.14.0](https://pypi.org/project/soundfile/0.14.0/) | `soundfile.write` | [soundfile-pcm16-bytes](ports/audio-encoding/soundfile/) | BSD-3-Clause |
| Sample standard animation easing curves | [pytweening 1.2.0](https://pypi.org/project/pytweening/1.2.0/) | `pytweening easing functions` | [pytweening-easing](ports/animation-curves/pytweening/) | MIT |

### Command lines, files and tables

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Derive CLI command names | [typer 0.29.3](https://pypi.org/project/typer/0.29.3/) | `typer.main.get_command_name` | [typer-command-name](ports/developer-utilities/typer/) | MIT |
| Quote executable paths for script headers | [distlib 0.4.4](https://pypi.org/project/distlib/0.4.4/) | `distlib.scripts.enquote_executable` | [distlib-quote-executable](ports/developer-utilities/distlib/) | PSF-2.0 |
| Group tasks by dependency level | [toposort 1.10](https://pypi.org/project/toposort/1.10/) | `toposort.toposort` | [toposort-dependency-layers](ports/developer-utilities/toposort/) | Apache-2.0 |
| Select names using shell wildcards | [wcmatch 12.0.4](https://pypi.org/project/wcmatch/12.0.4/) | `wcmatch.fnmatch.filter` | [wcmatch-wildcard-select](ports/developer-utilities/wcmatch/) | MIT |
| Sanitize Linux file names | [pathvalidate 3.3.1](https://pypi.org/project/pathvalidate/3.3.1/) | `pathvalidate.sanitize_filename` | [pathvalidate-clean-posix-name](ports/developer-utilities/pathvalidate/) | MIT |
| Wrap prose to a column width | [textwrap3 0.9.2](https://pypi.org/project/textwrap3/0.9.2/) | `textwrap3.wrap` | [textwrap3-wrap-words](ports/developer-utilities/textwrap3/) | PSF-2.0 |
| Align text columns | [texttable 1.7.4](https://pypi.org/project/texttable/1.7.4/) | `texttable.Texttable.draw` | [texttable-aligned-rows](ports/developer-utilities/texttable/) | MIT |
| Export a table to CSV | [prettytable 3.19.0](https://pypi.org/project/prettytable/3.19.0/) | `prettytable.PrettyTable.get_csv_string` | [prettytable-csv-export](ports/developer-utilities/prettytable/) | BSD-3-Clause |
| Normalize parameterized test names | [parameterized 0.9.0](https://pypi.org/project/parameterized/0.9.0/) | `parameterized.parameterized.to_safe_name` | [parameterized-test-name](ports/developer-utilities/parameterized/) | BSD-2-Clause |
| Style terminal text with ANSI colors | [colorama 0.4.6](https://pypi.org/project/colorama/0.4.6/) | `colorama.Fore / Back / Style` | [colorama-ansi-style](ports/developer-utilities/colorama/) | BSD-3-Clause |

### Web identifiers and wire formats

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Encode internationalized DNS names | [idna 3.20](https://pypi.org/project/idna/3.20/) | `idna.encode` | [idna-ascii-domain](ports/web-standards/idna/) | BSD-3-Clause |
| Encode a WebSocket server binary frame | [wsproto 1.3.2](https://pypi.org/project/wsproto/1.3.2/) | `wsproto.frame_protocol.FrameProtocol.send_data` | [wsproto-server-frame](ports/web-standards/wsproto/) | MIT |
| Append URL path segments | [hyperlink 21.0.0](https://pypi.org/project/hyperlink/21.0.0/) | `hyperlink.URL.child / to_uri` | [hyperlink-child-path](ports/web-standards/hyperlink/) | MIT |
| Encode ordered URL query pairs | [furl 2.1.4](https://pypi.org/project/furl/2.1.4/) | `furl.Query.encode` | [furl-query-string](ports/web-standards/furl/) | Unlicense |
| Normalize URI percent escapes | [rfc3986 2.0.0](https://pypi.org/project/rfc3986/2.0.0/) | `rfc3986.normalizers.normalize_percent_characters` | [rfc3986-normalize-escapes](ports/web-standards/rfc3986/) | Apache-2.0 |
| Expand RFC 6570 query templates | [uritemplate 4.2.0](https://pypi.org/project/uritemplate/4.2.0/) | `uritemplate.expand` | [uritemplate-expand-query](ports/web-standards/uritemplate/) | BSD-3-Clause OR Apache-2.0 |
| Match public suffix rules | [publicsuffix2 2.20191221](https://pypi.org/project/publicsuffix2/2.20191221/) | `publicsuffix2.PublicSuffixList.get_tld` | [publicsuffix2-suffix-match](ports/web-standards/publicsuffix2/) | MIT |
| Parse MIME header parameters | [python-multipart 0.0.34](https://pypi.org/project/python-multipart/0.0.34/) | `python_multipart.multipart.parse_options_header` | [python-multipart-header-options](ports/web-standards/python-multipart/) | Apache-2.0 |
| Apply WebSocket payload masking | [websocket-client 1.9.2](https://pypi.org/project/websocket-client/1.9.2/) | `websocket.ABNF.mask` | [websocket-client-apply-mask](ports/web-standards/websocket-client/) | Apache-2.0 |
| Serialize server-sent events | [sse-starlette 3.7.1](https://pypi.org/project/sse-starlette/3.7.1/) | `sse_starlette.ServerSentEvent.encode` | [sse-starlette-encode-event](ports/web-standards/sse-starlette/) | BSD-3-Clause |

### Compact identifiers and bit encodings

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Calculate a Luhn check digit | [python-stdnum 2.2](https://pypi.org/project/python-stdnum/2.2/) | `stdnum.luhn.calc_check_digit` | [python-stdnum-luhn-digit](ports/identifiers-and-bytes/python-stdnum/) | LGPL-2.1-or-later |
| Convert ISBN-10 to ISBN-13 | [isbnlib 3.10.14](https://pypi.org/project/isbnlib/3.10.14/) | `isbnlib.to_isbn13` | [isbnlib-isbn13](ports/identifiers-and-bytes/isbnlib/) | LGPL-3.0-only |
| Encode 128-bit ULIDs | [python-ulid 4.2.0](https://pypi.org/project/python-ulid/4.2.0/) | `ulid.ULID.from_bytes` | [python-ulid-encode-bytes](ports/identifiers-and-bytes/python-ulid/) | MIT |
| Encode an integer sequence with Hashids | [hashids 1.3.1](https://pypi.org/project/hashids/1.3.1/) | `hashids.Hashids.encode` | [hashids-encode-integers](ports/identifiers-and-bytes/hashids/) | MIT |
| Encode UUIDs in shortuuid's default alphabet | [shortuuid 1.0.13](https://pypi.org/project/shortuuid/1.0.13/) | `shortuuid.encode` | [shortuuid-compact-uuid](ports/identifiers-and-bytes/shortuuid/) | BSD-3-Clause |
| Encode number sequences with Sqids | [sqids 0.5.2](https://pypi.org/project/sqids/0.5.2/) | `sqids.Sqids.encode` | [sqids-sequence-id](ports/identifiers-and-bytes/sqids/) | MIT |
| Detect JPEG, PNG and GIF signatures | [filetype 1.2.0](https://pypi.org/project/filetype/1.2.0/) | `filetype.types.image.Jpeg / Png / Gif` | [filetype-image-signature](ports/identifiers-and-bytes/filetype/) | MIT |
| Identify Unicode byte order marks and encoding signatures | [charset-normalizer 3.5.3](https://pypi.org/project/charset-normalizer/3.5.3/) | `charset_normalizer.utils.identify_sig_or_bom` | [charset-normalizer-byte-order-mark](ports/identifiers-and-bytes/charset-normalizer/) | MIT |
| Render fixed-width integer bit arrays | [bitarray 3.12.4](https://pypi.org/project/bitarray/3.12.4/) | `bitarray.util.int2ba` | [bitarray-integer-bits](ports/identifiers-and-bytes/bitarray/) | PSF-2.0 |
| Pack variable-width unsigned fields | [bitstruct 8.24.0](https://pypi.org/project/bitstruct/8.24.0/) | `bitstruct.pack` | [bitstruct-pack-unsigned](ports/identifiers-and-bytes/bitstruct/) | MIT |

### HTML, CSS and bibliographic text

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Render Markdown ATX headings | [markdown2 2.5.5](https://pypi.org/project/markdown2/2.5.5/) | `markdown2.markdown` | [markdown2-atx-render](ports/document-processing/markdown2/) | MIT |
| Convert simple HTML paragraphs to Markdown | [html2text 2025.4.15](https://pypi.org/project/html2text/2025.4.15/) | `html2text.HTML2Text.handle` | [html2text-paragraph-markdown](ports/document-processing/html2text/) | GPL-3.0-or-later |
| Serialize HTML5 text and attributes | [html5lib 1.1](https://pypi.org/project/html5lib/1.1/) | `html5lib.serializer.HTMLSerializer.render` | [html5lib-serialize-element](ports/document-processing/html5lib/) | MIT |
| Parse CSS3 hexadecimal colors | [tinycss2 1.5.1](https://pypi.org/project/tinycss2/1.5.1/) | `tinycss2.color3.parse_color` | [tinycss2-hex-color](ports/document-processing/tinycss2/) | BSD-3-Clause |
| Translate simple CSS selectors to XPath | [cssselect 1.6.0](https://pypi.org/project/cssselect/1.6.0/) | `cssselect.GenericTranslator.css_to_xpath` | [cssselect-selector-xpath](ports/document-processing/cssselect/) | BSD-3-Clause |
| Escape CSS identifiers | [soupsieve 4.1.3](https://pypi.org/project/soupsieve/4.1.3/) | `soupsieve.escape` | [soupsieve-escape-identifier](ports/document-processing/soupsieve/) | MIT |
| Read RSS item titles and links | [feedparser 6.0.14](https://pypi.org/project/feedparser/6.0.14/) | `feedparser.parse` | [feedparser-rss-items](ports/document-processing/feedparser/) | BSD-2-Clause |
| Normalize simple BibTeX author names | [bibtexparser 1.4.4](https://pypi.org/project/bibtexparser/1.4.4/) | `bibtexparser.customization.getnames` | [bibtexparser-author-names](ports/document-processing/bibtexparser/) | BSD-3-Clause OR LGPL-3.0-or-later |
| Count words with punctuation retained | [textstat 0.7.13](https://pypi.org/project/textstat/0.7.13/) | `textstat.lexicon_count` | [textstat-word-count](ports/document-processing/textstat/) | MIT |
| Encode English surnames with Soundex | [jellyfish 1.3.0](https://pypi.org/project/jellyfish/1.3.0/) | `jellyfish.soundex` | [jellyfish-soundex-code](ports/document-processing/jellyfish/) | MIT |

### Sample statistics and array computation

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Return exact Fibonacci numbers | [mpmath 1.4.1](https://pypi.org/project/mpmath/1.4.1/) | `mpmath.fib` | [mpmath-fibonacci](ports/statistical-computing/mpmath/) | BSD-3-Clause |
| Calculate the original Mann–Kendall score and tau | [pymannkendall 1.4.3](https://pypi.org/project/pymannkendall/1.4.3/) | `pymannkendall.original_test` | [pymannkendall-trend-score](ports/statistical-computing/pymannkendall/) | MIT |
| Compute independent-sample Cohen's d | [pingouin 0.7.0](https://pypi.org/project/pingouin/0.7.0/) | `pingouin.compute_effsize` | [pingouin-cohen-d](ports/statistical-computing/pingouin/) | GPL-3.0-only |
| Find a sample's highest density interval | [arviz 0.22.0](https://pypi.org/project/arviz/0.22.0/) | `arviz.hdi` | [arviz-credible-interval](ports/statistical-computing/arviz/) | Apache-2.0 |
| Compute weighted sample quantiles | [corner 2.3.0](https://pypi.org/project/corner/2.3.0/) | `corner.quantile` | [corner-sample-quantiles](ports/statistical-computing/corner/) | BSD-2-Clause |
| Compute the first two sample L-moments | [lmoments3 1.0.8](https://pypi.org/project/lmoments3/1.0.8/) | `lmoments3.lmom_ratios` | [lmoments3-sample-lmoments](ports/statistical-computing/lmoments3/) | GPL-3.0-or-later |
| Compute trailing moving averages | [bottleneck 1.6.1](https://pypi.org/project/bottleneck/1.6.1/) | `bottleneck.move_mean` | [bottleneck-moving-mean](ports/statistical-computing/bottleneck/) | BSD-2-Clause |
| Flatten ragged integer lists | [awkward 2.15.1](https://pypi.org/project/awkward/2.15.1/) | `awkward.flatten` | [awkward-flatten-lists](ports/statistical-computing/awkward/) | BSD-3-Clause |
| Coalesce coordinate-format sparse entries | [sparse 0.19.3](https://pypi.org/project/sparse/0.19.3/) | `sparse.COO` | [sparse-coalesce-coordinates](ports/statistical-computing/sparse/) | BSD-3-Clause |
| Calculate squared distance covariance | [dcor 0.7](https://pypi.org/project/dcor/0.7/) | `dcor.distance_covariance_sqr` | [dcor-distance-covariance](ports/statistical-computing/dcor/) | MIT |

### Map tiles, color and audiovisual data

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Project WGS84 coordinates to Web Mercator | [pyproj 3.8.0](https://pypi.org/project/pyproj/3.8.0/) | `pyproj.Transformer.transform` | [pyproj-web-mercator](ports/geospatial-and-media/pyproj/) | MIT |
| Build map tile URLs | [xyzservices 2026.9.1](https://pypi.org/project/xyzservices/2026.9.1/) | `xyzservices.TileProvider.build_url` | [xyzservices-tile-url](ports/geospatial-and-media/xyzservices/) | BSD-3-Clause |
| Encode Web Mercator tile coordinates as a quadkey | [morecantile 7.1.0](https://pypi.org/project/morecantile/7.1.0/) | `morecantile.TileMatrixSet.quadkey` | [morecantile-quadkey](ports/geospatial-and-media/morecantile/) | MIT |
| Find the parent of an H3 cell | [h3 4.5.1](https://pypi.org/project/h3/4.5.1/) | `h3.cell_to_parent` | [h3-cell-parent](ports/geospatial-and-media/h3/) | Apache-2.0 |
| Build a hierarchical S2 cell token | [s2sphere 0.2.5](https://pypi.org/project/s2sphere/0.2.5/) | `s2sphere.CellId.from_face_pos_level / to_token` | [s2sphere-cell-token](ports/geospatial-and-media/s2sphere/) | MIT |
| Convert CIELAB to CIE XYZ | [colorspacious 1.1.2](https://pypi.org/project/colorspacious/1.1.2/) | `colorspacious.cspace_convert` | [colorspacious-lab-xyz](ports/geospatial-and-media/colorspacious/) | MIT |
| Convert normalized RGB to HSL | [colour 0.1.5](https://pypi.org/project/colour/0.1.5/) | `colour.rgb2hsl` | [colour-rgb-hsl](ports/geospatial-and-media/colour/) | BSD-3-Clause |
| Normalize audio sample peaks | [pyloudnorm 0.2.0](https://pypi.org/project/pyloudnorm/0.2.0/) | `pyloudnorm.normalize.peak` | [pyloudnorm-peak-normalize](ports/geospatial-and-media/pyloudnorm/) | MIT |
| Read plain WebVTT cues | [webvtt-py 0.8.0](https://pypi.org/project/webvtt-py/0.8.0/) | `webvtt.from_string` | [webvtt-py-cue-text](ports/geospatial-and-media/webvtt-py/) | MIT |
| Convert geodetic coordinates to Earth-centered coordinates | [pymap3d 3.2.0](https://pypi.org/project/pymap3d/3.2.0/) | `pymap3d.geodetic2ecef` | [pymap3d-ecef-position](ports/geospatial-and-media/pymap3d/) | BSD-2-Clause |

### Python source and configuration

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Map character offsets to source positions | [asttokens 3.0.2](https://pypi.org/project/asttokens/3.0.2/) | `asttokens.LineNumbers.offset_to_line` | [asttokens-source-positions](ports/source-and-configuration/asttokens/) | Apache-2.0 |
| Split Python source into physical lines | [parso 0.8.7](https://pypi.org/project/parso/0.8.7/) | `parso.utils.split_lines` | [parso-source-lines](ports/source-and-configuration/parso/) | MIT |
| Locate top-level Python definitions | [jedi 0.20.1](https://pypi.org/project/jedi/0.20.1/) | `jedi.Script.get_names` | [jedi-module-names](ports/source-and-configuration/jedi/) | MIT |
| Measure control-flow graph complexity | [mccabe 0.7.0](https://pypi.org/project/mccabe/0.7.0/) | `mccabe.PathGraph.complexity` | [mccabe-graph-complexity](ports/source-and-configuration/mccabe/) | MIT |
| Measure leading indentation | [pycodestyle 2.15.0](https://pypi.org/project/pycodestyle/2.15.0/) | `pycodestyle.expand_indent` | [pycodestyle-indent-widths](ports/source-and-configuration/pycodestyle/) | MIT |
| Look up nested dictionary values | [python-box 8.0.1](https://pypi.org/project/python-box/8.0.1/) | `box.Box.__getitem__` | [python-box-dotted-value](ports/source-and-configuration/python-box/) | MIT |
| Serialize an ordered TOML table | [toml 0.10.2](https://pypi.org/project/toml/0.10.2/) | `toml.dumps` | [toml-scalar-table](ports/source-and-configuration/toml/) | MIT |
| Resolve configuration templates | [configobj 5.0.9](https://pypi.org/project/configobj/5.0.9/) | `configobj.ConfigObj (template interpolation)` | [configobj-template-values](ports/source-and-configuration/configobj/) | BSD-3-Clause |
| Serialize a flat XML record | [dicttoxml 1.7.16](https://pypi.org/project/dicttoxml/1.7.16/) | `dicttoxml.dicttoxml` | [dicttoxml-record-xml](ports/source-and-configuration/dicttoxml/) | GPL-2.0-only |
| Resolve local JSON aliases | [jsonref 1.1.0](https://pypi.org/project/jsonref/1.1.0/) | `jsonref.replace_refs` | [jsonref-local-alias](ports/source-and-configuration/jsonref/) | MIT |

### Web application utilities

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Format HTTP dates | [waitress 3.0.2](https://pypi.org/project/waitress/3.0.2/) | `waitress.utilities.build_http_date` | [waitress-http-date](ports/web-application-utilities/waitress/) | ZPL-2.1 |
| Parse Gunicorn TCP bind addresses | [gunicorn 27.0.1](https://pypi.org/project/gunicorn/27.0.1/) | `gunicorn.util.parse_address` | [gunicorn-bind-address](ports/web-application-utilities/gunicorn/) | MIT |
| Render an ASGI request target for access logs | [uvicorn 0.55.0](https://pypi.org/project/uvicorn/0.55.0/) | `uvicorn.protocols.utils.get_path_with_query_string` | [uvicorn-request-target](ports/web-application-utilities/uvicorn/) | BSD-3-Clause |
| Parse a delimited list of integers | [webargs 8.7.1](https://pypi.org/project/webargs/8.7.1/) | `webargs.fields.DelimitedList.deserialize` | [webargs-delimited-ints](ports/web-application-utilities/webargs/) | MIT |
| Build an OpenAPI operation document | [apispec 6.10.1](https://pypi.org/project/apispec/6.10.1/) | `apispec.APISpec.path / to_dict` | [apispec-operation-document](ports/web-application-utilities/apispec/) | MIT |
| Match an explicit CORS origin | [flask-cors 6.0.5](https://pypi.org/project/flask-cors/6.0.5/) | `flask_cors.core.get_cors_origins` | [flask-cors-origin-match](ports/web-application-utilities/flask-cors/) | MIT |
| Render an HTML element | [dominate 3.1.0](https://pypi.org/project/dominate/3.1.0/) | `dominate.tags` | [dominate-html-element](ports/web-application-utilities/dominate/) | LGPL-3.0-or-later |
| Read CSS color channels | [cssutils 2.15.0](https://pypi.org/project/cssutils/2.15.0/) | `cssutils.css.ColorValue` | [cssutils-color-channels](ports/web-application-utilities/cssutils/) | LGPL-3.0-or-later |
| Minify CSS length declarations | [csscompressor 0.9.5](https://pypi.org/project/csscompressor/0.9.5/) | `csscompressor.compress` | [csscompressor-compact-lengths](ports/web-application-utilities/csscompressor/) | BSD-3-Clause |
| Encode a binary Engine.IO message | [python-engineio 4.15.1](https://pypi.org/project/python-engineio/4.15.1/) | `engineio.packet.Packet.encode` | [python-engineio-binary-packet](ports/web-application-utilities/python-engineio/) | MIT |

### Files and interchange formats

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Decode grayscale PNG scanlines | [pypng 0.20220715.0](https://pypi.org/project/pypng/0.20220715.0/) | `png.Reader.read` | [pypng-gray-pixels](ports/files-and-exchange/pypng/) | MIT |
| Convert OLE FILETIME timestamps | [olefile 0.47](https://pypi.org/project/olefile/0.47/) | `olefile.olefile.filetime2datetime` | [olefile-filetime](ports/files-and-exchange/olefile/) | BSD-2-Clause |
| Decode DOS archive timestamps | [rarfile 4.5](https://pypi.org/project/rarfile/4.5/) | `rarfile.parse_dos_time` | [rarfile-dos-timestamp](ports/files-and-exchange/rarfile/) | ISC |
| Transform a PDF point | [pdfminer.six 20260107](https://pypi.org/project/pdfminer.six/20260107/) | `pdfminer.utils.apply_matrix_pt` | [pdfminer-six-page-transform](ports/files-and-exchange/pdfminer.six/) | MIT |
| Intersect PDF bounding boxes | [pdfplumber 0.11.11](https://pypi.org/project/pdfplumber/0.11.11/) | `pdfplumber.utils.geometry.get_bbox_overlap` | [pdfplumber-box-overlap](ports/files-and-exchange/pdfplumber/) | MIT |
| Convert PDF layout lengths to points | [fpdf2 2.9.0](https://pypi.org/project/fpdf2/2.9.0/) | `fpdf.util.get_scale_factor` | [fpdf2-points](ports/files-and-exchange/fpdf2/) | LGPL-3.0-only |
| Encode integer OSC messages | [python-osc 1.10.3](https://pypi.org/project/python-osc/1.10.3/) | `pythonosc.osc_message_builder.OscMessageBuilder` | [python-osc-int-message](ports/files-and-exchange/python-osc/) | Unlicense |
| Read an HLS media segment list | [m3u8 6.0.0](https://pypi.org/project/m3u8/6.0.0/) | `m3u8.loads` | [m3u8-media-segments](ports/files-and-exchange/m3u8/) | MIT |
| Compose SRT subtitle files | [srt 3.5.3](https://pypi.org/project/srt/3.5.3/) | `srt.compose` | [srt-subtitle-file](ports/files-and-exchange/srt/) | MIT |
| Map CAN FD payload sizes to data length codes | [python-can 4.6.1](https://pypi.org/project/python-can/4.6.1/) | `can.util.len2dlc / dlc2len` | [python-can-fd-lengths](ports/files-and-exchange/python-can/) | LGPL-3.0-only |

### Collections and identifiers

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Union half-open intervals | [portion 2.6.3](https://pypi.org/project/portion/2.6.3/) | `portion.closedopen / Interval.__or__` | [portion-interval-union](ports/collections-and-identifiers/portion/) | LGPL-3.0-or-later |
| Query labelled half-open intervals | [intervaltree 3.2.1](https://pypi.org/project/intervaltree/3.2.1/) | `intervaltree.IntervalTree.overlap` | [intervaltree-overlap-query](ports/collections-and-identifiers/intervaltree/) | Apache-2.0 |
| Order dictionary entries by value | [sortedcollections 2.1.0](https://pypi.org/project/sortedcollections/2.1.0/) | `sortedcollections.ValueSortedDict` | [sortedcollections-value-order](ports/collections-and-identifiers/sortedcollections/) | Apache-2.0 |
| Drain an updatable priority queue | [heapdict 1.0.1](https://pypi.org/project/heapdict/1.0.1/) | `heapdict.heapdict.popitem` | [heapdict-priority-drain](ports/collections-and-identifiers/heapdict/) | BSD-3-Clause |
| Compare two MinHash signatures | [datasketch 2.0.0](https://pypi.org/project/datasketch/2.0.0/) | `datasketch.MinHash.jaccard` | [datasketch-minhash-similarity](ports/collections-and-identifiers/datasketch/) | MIT |
| Convert digital storage quantities | [bitmath 2.1.1](https://pypi.org/project/bitmath/2.1.1/) | `bitmath.Bitmath conversion methods` | [bitmath-unit-conversion](ports/collections-and-identifiers/bitmath/) | MIT |
| Merge IPv4 networks | [netaddr 1.3.0](https://pypi.org/project/netaddr/1.3.0/) | `netaddr.cidr_merge` | [netaddr-merge-cidrs](ports/collections-and-identifiers/netaddr/) | BSD-3-Clause |
| Format structured phone numbers as E.164 | [phonenumbers 9.0.44](https://pypi.org/project/phonenumbers/9.0.44/) | `phonenumbers.format_number` | [phonenumbers-e164](ports/collections-and-identifiers/phonenumbers/) | Apache-2.0 |
| Write Roman numerals | [roman 5.2](https://pypi.org/project/roman/5.2/) | `roman.toRoman` | [roman-numerals](ports/collections-and-identifiers/roman/) | ZPL-2.1 |
| Encode bytes in Base45 | [base45 0.4.4](https://pypi.org/project/base45/0.4.4/) | `base45.b45encode` | [base45-encode](ports/collections-and-identifiers/base45/) | BSD-2-Clause |

### Language processing

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Convert word-frequency scales | [wordfreq 3.1.1](https://pypi.org/project/wordfreq/3.1.1/) | `wordfreq.zipf_to_freq / freq_to_zipf` | [wordfreq-zipf-frequency](ports/language-processing/wordfreq/) | Apache-2.0 |
| Segment joined English words | [wordninja 2.0.0](https://pypi.org/project/wordninja/2.0.0/) | `wordninja.LanguageModel.split` | [wordninja-segment-words](ports/language-processing/wordninja/) | MIT |
| Find the longest matching character prefix | [pygtrie 2.6.2](https://pypi.org/project/pygtrie/2.6.2/) | `pygtrie.CharTrie.longest_prefix` | [pygtrie-longest-prefix](ports/language-processing/pygtrie/) | Apache-2.0 |
| Extract keyword spans | [flashtext 2.7](https://pypi.org/project/flashtext/2.7/) | `flashtext.KeywordProcessor.extract_keywords` | [flashtext-keyword-spans](ports/language-processing/flashtext/) | MIT |
| Convert hiragana to katakana | [jaconv 0.5.0](https://pypi.org/project/jaconv/0.5.0/) | `jaconv.hira2kata` | [jaconv-katakana](ports/language-processing/jaconv/) | MIT |
| Place Mandarin tone diacritics | [pypinyin 0.55.0](https://pypi.org/project/pypinyin/0.55.0/) | `pypinyin.contrib.tone_convert.tone3_to_tone` | [pypinyin-tone-marks](ports/language-processing/pypinyin/) | MIT |
| Convert Greek letter macros to Unicode | [pylatexenc 2.11](https://pypi.org/project/pylatexenc/2.11/) | `pylatexenc.latex2text.LatexNodes2Text` | [pylatexenc-greek-symbols](ports/language-processing/pylatexenc/) | MIT |
| Split text into grapheme clusters | [uniseg 0.10.1](https://pypi.org/project/uniseg/0.10.1/) | `uniseg.graphemecluster.grapheme_clusters` | [uniseg-graphemes](ports/language-processing/uniseg/) | MIT |
| Find hyphenation positions using supplied patterns | [pyphen 0.19.0](https://pypi.org/project/pyphen/0.19.0/) | `pyphen.Pyphen.positions` | [pyphen-pattern-hyphens](ports/language-processing/pyphen/) | GPL-2.0-or-later OR LGPL-2.1-or-later OR MPL-1.1 |
| Remove Unicode category C characters | [sacremoses 0.2.0](https://pypi.org/project/sacremoses/0.2.0/) | `sacremoses.MosesPunctNormalizer.remove_control_chars` | [sacremoses-remove-controls](ports/language-processing/sacremoses/) | MIT |

### Finance and engineering

| Use case | Reference release | Python API | Rust crate | License |
| --- | --- | --- | --- | --- |
| Discount a cash-flow series | [numpy-financial 1.0.0](https://pypi.org/project/numpy-financial/1.0.0/) | `numpy_financial.npv` | [numpy-financial-net-present-value](ports/finance-and-engineering/numpy-financial/) | BSD-3-Clause |
| Convert decimal money to minor units | [py-moneyed 3.0](https://pypi.org/project/py-moneyed/3.0/) | `moneyed.Money.get_amount_in_sub_unit` | [py-moneyed-minor-units](ports/finance-and-engineering/py-moneyed/) | BSD-3-Clause |
| Add business days to a date | [business-calendar 0.2.1](https://pypi.org/project/business-calendar/0.2.1/) | `business_calendar.Calendar.addbusdays` | [business-calendar-business-offset](ports/finance-and-engineering/business-calendar/) | MIT |
| Measure great-circle distance | [haversine 2.9.0](https://pypi.org/project/haversine/2.9.0/) | `haversine.haversine` | [haversine-great-circle](ports/finance-and-engineering/haversine/) | MIT |
| Convert static XYZ Euler angles to a quaternion | [transforms3d 0.4.2](https://pypi.org/project/transforms3d/0.4.2/) | `transforms3d.euler.euler2quat` | [transforms3d-euler-quaternion](ports/finance-and-engineering/transforms3d/) | BSD-2-Clause |
| Simulate a PID controller | [simple-pid 2.0.1](https://pypi.org/project/simple-pid/2.0.1/) | `simple_pid.PID` | [simple-pid-controller-outputs](ports/finance-and-engineering/simple-pid/) | MIT |
| Run a named finite-state machine | [transitions 0.9.3](https://pypi.org/project/transitions/0.9.3/) | `transitions.Machine` | [transitions-state-trace](ports/finance-and-engineering/transitions/) | MIT |
| Serialize directed graphs to DOT | [pydot 4.0.1](https://pypi.org/project/pydot/4.0.1/) | `pydot.Dot.to_string` | [pydot-directed-graph](ports/finance-and-engineering/pydot/) | MIT |
| Enumerate all-different assignments | [python-constraint 1.4.0](https://pypi.org/project/python-constraint/1.4.0/) | `constraint.AllDifferentConstraint` | [python-constraint-distinct-assignments](ports/finance-and-engineering/python-constraint/) | BSD-2-Clause |
| Evaluate a SISO transfer function | [control 0.10.2](https://pypi.org/project/control/0.10.2/) | `control.evalfr` | [control-transfer-response](ports/finance-and-engineering/control/) | BSD-3-Clause |

### Quick start

Install stable Rust and Cargo, then start the SQLite example. All 414 servers listen on loopback by default. Set `BIND_ADDR` to choose another address.

```sh
git clone https://github.com/hiraba/api-python2rust.git
cd api-python2rust
cargo run --locked -p datasette-rows
```

In a second terminal, request the sample books table.

```sh
curl 'http://127.0.0.1:8002/data/books.json?_shape=array'
```

```json
[{"id":1,"title":"Rust"},{"id":2,"title":"Python"}]
```

| Start a server | Try a request |
| --- | --- |
| `cargo run --locked -p todo-api` | `curl http://127.0.0.1:8000/todos` |
| `cargo run --locked -p httpbin-inspect` | `curl -A 'my-client/1.0' http://127.0.0.1:8001/user-agent` |
| `cargo run --locked -p datasette-rows` | `curl 'http://127.0.0.1:8002/data/books.json?_shape=arrayfirst'` |
| `cargo run --locked -p qrgen-api-rs` | `curl -o qr.png 'http://127.0.0.1:8003/qr?text=hello'` |
| `cargo run --locked -p mini-text-tools` | `curl 'http://127.0.0.1:8004/slug?text=Hello+World'` |
| `cargo run --locked -p beets-library` | `curl 'http://127.0.0.1:8005/stats'` |
| `cargo run --locked -p thumbor-fit` | `curl 'http://127.0.0.1:8006/unsafe/fit-in/120x80/demo.png' -o resized.png` |
| `cargo run --locked -p healthchecks-list` | `curl -H "X-Api-Key: $CHECKS_READ_KEY" 'http://127.0.0.1:8007/api/v1/checks/?tag=ops'` |
| `cargo run --locked -p wger-catalog` | `curl 'http://127.0.0.1:8008/api/v2/equipment/?limit=2'` |
| `cargo run --locked -p anitya-projects` | `curl 'http://127.0.0.1:8009/api/v2/projects/?items_per_page=2&page=1'` |

For Healthchecks, set the same 32-character `CHECKS_READ_KEY` in both terminals. The per-port READMEs describe how to load your own data.

### Package, notebook, calendar and map examples

The four port READMEs above include launch commands and sample requests. The [reference fixtures](docs/next-ports.md) document the pinned upstream sources and how to reproduce their own tests.

### Verification

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
```

Run the HTTP comparisons with Python 3.11 after building the workspace. These commands are for macOS and Linux. Each test server uses an available loopback port.

```sh
python3.11 -m venv .venv-todo
.venv-todo/bin/pip install -r ports/task-management/todo/tests/requirements.txt
.venv-todo/bin/python ports/task-management/todo/tests/compare.py

python3.11 -m venv .venv-ports
.venv-ports/bin/pip install -r tests/requirements.txt
.venv-ports/bin/python tests/compare_ports.py

python3.11 -m venv .venv-qr
.venv-qr/bin/pip install -r tests/requirements-qr.txt
.venv-qr/bin/python tests/compare_text_qr.py
```

For beets, Thumbor, Healthchecks, wger and Anitya, run the following from the repository root on Linux or macOS. The script requires Git and Python 3.13, fetches each pinned upstream, installs it in a temporary virtual environment and compares real responses.

```sh
for port in beets thumbor healthchecks wger anitya; do
  sh tests/run_catalog_comparison.sh "$port" || exit 1
done
```

Run the four file and discovery comparisons individually. Python 3.11 is required for pypiserver, Jupyter and Radicale, and Python 3.12 for MapProxy.

```sh
for port in pypiserver jupyter radicale mapproxy; do
  sh tests/run_catalog_comparison.sh "$port" || exit 1
done
```

Compare the ten library ports with their pinned Python 3.12 packages.

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --workspace --locked
.venv-libraries/bin/python tests/compare_libraries.py
```

### Ecosystem comparisons

Run the 30 web, data and utility comparisons in a separate Python 3.12 environment. To test a single port, append its crate name with `--port`.

```sh
python3.12 -m venv .venv-ecosystem
.venv-ecosystem/bin/pip install -r tests/requirements-ecosystem.txt
cargo build --workspace --locked
.venv-ecosystem/bin/python tests/compare_ecosystem.py
```

### Toolkit comparisons

Compare the 30 messaging, text, array and data toolkit ports with Python 3.12. Use `--port CRATE` to select a single endpoint.

```sh
python3.12 -m venv .venv-toolkit
.venv-toolkit/bin/pip install -r tests/requirements-toolkit.txt
cargo build --workspace --locked
.venv-toolkit/bin/python tests/compare_toolkit.py
```

### Applied library comparisons

Compare the 30 model, visualization, infrastructure and media ports with Python 3.12. Use `--port CRATE` to select a single endpoint.

```sh
python3.12 -m venv .venv-applied
.venv-applied/bin/pip install -r tests/requirements-applied.txt
cargo build --workspace --locked
.venv-applied/bin/python tests/compare_applied.py
```

### Interoperability comparisons

Compare the 30 notebook, interchange, calendar, document and collection ports with Python 3.12. Use `--port CRATE` to select a single endpoint.

```sh
python3.12 -m venv .venv-interop
.venv-interop/bin/pip install -r tests/requirements-interop.txt
cargo build --workspace --locked
.venv-interop/bin/python tests/compare_interop.py
```

### Domain library comparisons

Compare the 30 developer tool, document, text and scientific computing ports with Python 3.12. Use `--port CRATE` to select a single endpoint.

```sh
python3.12 -m venv .venv-domain
.venv-domain/bin/pip install -r tests/requirements-domain.txt
cargo build --workspace --locked
.venv-domain/bin/python tests/compare_domain.py
```

### Specialist library comparisons

Compare the 30 configuration, record processing, protocol, calendar, search and simulation ports with Python 3.12. Use `--port CRATE` to select a single endpoint.

```sh
python3.12 -m venv .venv-specialist
.venv-specialist/bin/pip install -r tests/requirements-specialist.txt
cargo build --workspace --locked
.venv-specialist/bin/python tests/compare_specialist.py
```

### Computing library comparisons

Compare the 30 scheduling, serialization, language, geographic and numerical computing ports with Python 3.12. The comparison environment includes JAX for the Keras NumPy backend. Use `--port CRATE` to select a single endpoint.

```sh
python3.12 -m venv .venv-computing
.venv-computing/bin/pip install -r tests/requirements-computing.txt
cargo build --workspace --locked
.venv-computing/bin/python tests/compare_computing.py
```

### Expansion library comparisons

Compare the 60 development, protocol, file format, language, scientific and media ports with Python 3.12. Use `--port CRATE` to select a single endpoint.

```sh
python3.12 -m venv .venv-expansion
.venv-expansion/bin/pip install -r tests/requirements-expansion.txt
cargo build --workspace --locked
.venv-expansion/bin/python tests/compare_expansion.py
```

### Standards and scientific library comparisons

Compare the 60 CLI, Web standards, identifier, document, statistics and geospatial/media ports with Python 3.12. Use `--port CRATE` to select a single endpoint.

```sh
python3.12 -m venv .venv-standards
.venv-standards/bin/pip install -r tests/requirements-standards.txt
cargo build --workspace --locked
.venv-standards/bin/python tests/compare_standards.py
```

### Practical library comparisons

Compare the 60 source, web, file, collection, language and engineering ports with Python 3.12. Use `--port CRATE` to select a single endpoint.

```sh
python3.12 -m venv .venv-practical
.venv-practical/bin/pip install -r tests/requirements-practical.txt
cargo build --workspace --locked
.venv-practical/bin/python tests/compare_practical.py
```

### Contributing a port

Place the crate and its README under `ports/<use-case>/<project>/`. Register it in the Cargo workspace and in the catalog above. Document the upstream revision, supported endpoints, known differences and license in English and Japanese. Include a test that sends the same input to both implementations.

Shared tests and documentation use BSD-3-Clause. Each port ships its upstream license in its own directory. [Shared license](LICENSE)

## 日本語

Python製OSSのHTTP API 14件とライブラリAPI 400件を用途別にRustへ移植したコレクションです。各移植を単独で起動できます。ライブラリ版はRustから直接呼び出せるほか、付属のHTTPサーバーからも試せます。

| 用途 | 移植元 | 実装した範囲 | Rust 版・使い方 | ライセンス |
| --- | --- | --- | --- | --- |
| タスク管理 | [Flask-RESTful 0.3.10](https://github.com/flask-restful/flask-restful/blob/88cce53a8cd65830bf1815185a42ba24e5db78c6/examples/todo.py) | 公式 ToDo サンプルの一覧・取得・登録・更新・削除 | [todo-api](ports/task-management/todo/) | BSD-3-Clause |
| HTTP 診断 | [httpbin 0.10.4](https://github.com/psf/httpbin/blob/f7b02ae1c6f760a26d08e0e080097e6c9b2cc923/httpbin/core.py) | IP・User-Agent の確認、UUID v4・robots.txt の応答 | [httpbin-inspect](ports/http-diagnostics/httpbin/) | MIT または ISC |
| SQLite データ配信 | [Datasette 0.65.1](https://github.com/simonw/datasette/tree/b9bcd6b6aefe77539abf10c073c1f6666f464e01) | SQLite の通常テーブルを JSON オブジェクト配列・先頭列の配列で取得 | [datasette-rows](ports/data-publishing/datasette/) | Apache-2.0 |
| QR コード生成 | [qrgen-api 0.1.0](https://github.com/sen-ltd/qrgen-api/tree/a64b71cd5d5334b5101978818015820cf24af20d) | GET・POST で PNG / SVG を生成、色・余白・誤り訂正を指定 | [qrgen-api-rs](ports/qr-generation/qrgen/) | MIT |
| 文字列変換 | [mini-tools](https://github.com/wminno/mini-tools/blob/c2880774572dd8056e394795a2bf595afc9c875b/server.py) | URL 用スラッグ、4種のハッシュ、Base64 の符号化・復号 | [mini-text-tools](ports/text-processing/mini-tools/) | MIT |
| 音楽ライブラリ | [beets](https://github.com/beetbox/beets/blob/61ae14e0f7291df1588b300b2ac72072bb697950/docs/plugins/web.rst) | beetsのSQLiteライブラリから曲の一覧・詳細と曲数・アルバム数を取得。 | [beets-library](ports/music-library/beets/) | MIT |
| 画像リサイズ | [thumbor](https://github.com/thumbor/thumbor/blob/3c8f2c5515f126a397ec8987fd5c4a98421c96be/docs/usage.md) | ローカルPNGを縦横比を保ったまま指定サイズに収める。 | [thumbor-fit](ports/image-resizing/thumbor/) | MIT |
| 定期ジョブ監視 | [healthchecks](https://github.com/healthchecks/healthchecks/blob/9fc1695a25d2dfca8ae6b2f1948f297c3b26e1ac/hc/api/tests/test_list_checks.py) | 読み取り専用キーで1プロジェクトの監視項目を取得し、タグ・スラッグで絞り込み。 | [healthchecks-list](ports/job-monitoring/healthchecks/) | BSD-3-Clause |
| 運動カタログ | [wger](https://github.com/wger-project/wger/blob/6a8c5f7d67b50fe12f833b09dd67b47f527c65bf/wger/exercises/api/views.py) | 器具・種目カテゴリーの一覧とオフセットによるページ切り替え。 | [wger-catalog](ports/fitness-catalog/wger/) | AGPL-3.0-or-later |
| リリース追跡 | [anitya](https://github.com/fedora-infra/anitya/blob/2852048f14ccd25164e80f612fc5a14e0d4dc930/anitya/api_v2.py) | 履歴を含むリリース情報をページ分割し、プロジェクト名・エコシステムで検索。 | [anitya-projects](ports/release-tracking/anitya/) | GPL-2.0-or-later |
| パッケージ配布 | [pypiserver 2.4.3](https://github.com/pypiserver/pypiserver/tree/14d1e994dc4160ffb1cd36191a72dc5005cb9aef) | Pythonパッケージの一覧・SHA-256付き配布リンク・ファイル取得 | [pypiserver-index](ports/package-index/pypiserver/) | Zlib |
| ノートブック閲覧 | [Jupyter Server 2.21.1](https://github.com/jupyter-server/jupyter_server/tree/ca88f7e002cb545bebec3c91ac1bb9bed955fe34/jupyter_server/services/contents) | トークン認証付きでノートブックの本文・ディレクトリ情報を取得 | [jupyter-contents](ports/notebook-files/jupyter-server/) | BSD-3-Clause |
| カレンダーの予定 | [Radicale 3.9.2](https://github.com/Kozea/Radicale/tree/c21fa452214211a487536d963cd659b86dd752a5/radicale/app) | iCalendar形式の予定とETagを取得 | [radicale-events](ports/calendar-sync/radicale/) | GPL-3.0-or-later |
| 地図レイヤー検索 | [MapProxy 8.1.1](https://github.com/mapproxy/mapproxy/tree/f75c3b4e6da939f0f1d6f02e06c6fa47ad55fc57/mapproxy/service) | MapProxyのYAML設定からWMS 1.1.1のレイヤー一覧を配信 | [mapproxy-capabilities](ports/map-services/mapproxy/) | Apache-2.0 |

### ライブラリAPIの移植

| 用途 | 比較した原版 | 実装した機能 | Rustクレート・使い方 | ライセンス |
| --- | --- | --- | --- | --- |
| 度数の集計 | [NumPy 2.5.5](https://pypi.org/project/numpy/2.5.5/) | 非負整数の出現回数を集計。重みと最小ビン数を指定可能。 | [numpy-bincount](ports/numerical-counting/numpy/) | BSD-3-Clause |
| カテゴリ変数の符号化 | [pandas 3.1.1](https://pypi.org/project/pandas/3.1.1/) | 文字列とnullの配列からカテゴリ番号と一意な値を取得。 | [pandas-factorize](ports/categorical-data/pandas/) | BSD-3-Clause |
| ベクトル間距離 | [SciPy 1.18.1](https://pypi.org/project/scipy/1.18.1/) | 同じ長さのベクトルで重み付きユークリッド距離・マンハッタン距離を計算。 | [scipy-distance](ports/vector-distances/scipy/) | BSD-3-Clause |
| 分類モデルの評価 | [scikit-learn 1.9.1](https://pypi.org/project/scikit-learn/1.9.1/) | 整数クラスの混同行列を作成。ラベルの選択・並べ替えと正規化に対応。 | [sklearn-confusion](ports/classification-metrics/scikit-learn/) | BSD-3-Clause |
| グラフ解析 | [NetworkX 3.7](https://pypi.org/project/networkx/3.7/) | 無向グラフを孤立点も含めて連結成分に分割。 | [networkx-components](ports/graph-analysis/networkx/) | BSD-3-Clause |
| 画像の反転 | [Pillow 13.0.0](https://pypi.org/project/Pillow/13.0.0/) | アルファ値を含むPNGの画素を左右・上下に反転。 | [pillow-orientation](ports/image-orientation/pillow/) | MIT-CMU |
| 整数の約数 | [SymPy 1.14.0](https://pypi.org/project/sympy/1.14.0/) | 32ビット符号付き整数の正の約数を列挙。真の約数だけの取得にも対応。 | [sympy-divisors](ports/number-theory/sympy/) | BSD-3-Clause |
| 色空間変換 | [Matplotlib 3.11.2](https://pypi.org/project/matplotlib/3.11.2/) | 0〜1のRGB・HSVの色を一括で相互変換。 | [matplotlib-colors](ports/color-conversion/matplotlib/) | Matplotlib |
| トークン列処理 | [NLTK 3.10.4](https://pypi.org/project/nltk/3.10.4/) | トークン列からn-gramを生成。左右のパディングを指定可能。 | [nltk-ngrams](ports/token-sequences/nltk/) | Apache-2.0 |
| HTML本文抽出 | [Beautiful Soup 4.15.0](https://pypi.org/project/beautifulsoup4/4.15.0/) | HTML5文書からテキストを抽出。区切り文字と各テキストの空白除去を指定可能。 | [beautifulsoup-text](ports/html-text/beautifulsoup/) | MIT |

### Web・テンプレート

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| Unicode・ASCIIのURLスラッグ | [Django 6.1.3](https://pypi.org/project/Django/6.1.3/) | `django.utils.text.slugify` | [django-slug](ports/web-text/django/) | BSD-3-Clause |
| 指定した環境変数から入れ子の設定を生成 | [Flask 3.1.3](https://pypi.org/project/Flask/3.1.3/) | `flask.Config.from_prefixed_env` | [flask-config](ports/app-config/flask/) | BSD-3-Clause |
| POSIX仕様のファイル名正規化 | [Werkzeug 3.1.9](https://pypi.org/project/Werkzeug/3.1.9/) | `werkzeug.utils.secure_filename` | [werkzeug-filename](ports/filenames/werkzeug/) | BSD-3-Clause |
| HTTP Linkヘッダーとパラメーターの解析 | [requests 2.34.2](https://pypi.org/project/requests/2.34.2/) | `requests.utils.parse_header_links` | [requests-links](ports/http-headers/requests/) | Apache-2.0 |
| 複数値を持つクエリ文字列の復号 | [httpx 0.29.0](https://pypi.org/project/httpx/0.29.0/) | `httpx.QueryParams.multi_items` | [httpx-query](ports/query-strings/httpx/) | BSD-3-Clause |
| リダイレクト履歴から再試行間隔を計算 | [urllib3 2.8.0](https://pypi.org/project/urllib3/2.8.0/) | `urllib3.util.Retry.get_backoff_time` | [urllib3-backoff](ports/retry-timing/urllib3/) | MIT |
| 型付きルートとパスの照合 | [starlette 1.10.0](https://pypi.org/project/starlette/1.10.0/) | `starlette.routing.compile_path` | [starlette-routes](ports/url-routing/starlette/) | BSD-3-Clause |
| テンプレートのデータを指定列数で分割・補完 | [Jinja2 3.1.6](https://pypi.org/project/Jinja2/3.1.6/) | `jinja2.filters.do_batch` | [jinja-batch](ports/template-data/jinja2/) | BSD-3-Clause |
| 文字列のHTML特殊文字をエスケープ | [MarkupSafe 3.0.4](https://pypi.org/project/MarkupSafe/3.0.4/) | `markupsafe.escape` | [markupsafe-escape](ports/markup-escaping/markupsafe/) | BSD-3-Clause |
| JSONフィールドの選択・除外とnullの除去 | [fastapi 0.165.0](https://pypi.org/project/fastapi/0.165.0/) | `fastapi.encoders.jsonable_encoder` | [fastapi-encoder](ports/json-encoding/fastapi/) | MIT |

### データ形式・検証

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 接続URLの生成・エンコード・パスワードのマスク | [SQLAlchemy 2.1.9](https://pypi.org/project/SQLAlchemy/2.1.9/) | `sqlalchemy.engine.URL.render_as_string` | [sqlalchemy-url](ports/database-urls/sqlalchemy/) | MIT |
| 十進・二進単位のバイト数とビット数を変換 | [pydantic 2.14.4](https://pypi.org/project/pydantic/2.14.4/) | `pydantic.ByteSize` | [pydantic-bytes](ports/unit-parsing/pydantic/) | MIT |
| Draft 2020-12の基本キーワードで入れ子のJSONを検証 | [jsonschema 4.26.0](https://pypi.org/project/jsonschema/4.26.0/) | `jsonschema.Draft202012Validator.is_valid` | [jsonschema-core](ports/schema-validation/jsonschema/) | MIT |
| エスケープを含むJSON Pointerで値を取得 | [jsonpointer 3.12](https://pypi.org/project/jsonpointer/3.12/) | `jsonpointer.resolve_pointer` | [jsonpointer-resolve](ports/json-navigation/jsonpointer/) | BSD-3-Clause |
| RFC 6902の操作列をJSON文書に適用 | [jsonpatch 1.48](https://pypi.org/project/jsonpatch/1.48/) | `jsonpatch.apply_patch` | [jsonpatch-apply](ports/json-editing/jsonpatch/) | BSD-3-Clause |
| TOMLのテーブル・配列・スカラーを読み込み | [tomli 2.5.0](https://pypi.org/project/tomli/2.5.0/) | `tomli.loads` | [tomli-read](ports/toml-data/tomli/) | MIT |
| PEP 440のバージョンを正規化して整列 | [packaging 26.4](https://pypi.org/project/packaging/26.4/) | `packaging.version.Version` | [packaging-versions](ports/version-ordering/packaging/) | Apache-2.0 OR BSD-2-Clause |
| Excelのセル・行・列のA1範囲を数値化 | [openpyxl 3.1.5](https://pypi.org/project/openpyxl/3.1.5/) | `openpyxl.utils.cell.range_boundaries` | [openpyxl-ranges](ports/spreadsheet-addresses/openpyxl/) | MIT |
| 元の辞書を保持して入れ子の値を更新 | [toolz 1.2.0](https://pypi.org/project/toolz/1.2.0/) | `toolz.dicttoolz.assoc_in` | [toolz-assoc](ports/nested-data/toolz/) | BSD-3-Clause |

### 開発ツール・表示

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 絶対・相対許容誤差で数列を比較 | [pytest 9.2.0](https://pypi.org/project/pytest/9.2.0/) | `pytest.approx` | [pytest-approx](ports/numeric-testing/pytest/) | MIT |
| 開区間・閉区間でCLI整数を検証・丸め込み | [click 8.5.1](https://pypi.org/project/click/8.5.1/) | `click.IntRange.convert` | [click-int-range](ports/cli-parameters/click/) | BSD-3-Clause |
| バイト数を十進SI単位で表示 | [rich 15.0.0](https://pypi.org/project/rich/15.0.0/) | `rich.filesize.decimal` | [rich-filesize](ports/display-formatting/rich/) | MIT |
| 4言語の規則で語句の一覧を整形 | [Babel 2.19.0](https://pypi.org/project/Babel/2.19.0/) | `babel.lists.format_list` | [babel-lists](ports/internationalization/babel/) | BSD-3-Clause |
| LRUキャッシュの読み書き・削除と追い出しを再現 | [cachetools 8.0.4](https://pypi.org/project/cachetools/8.0.4/) | `cachetools.LRUCache` | [cachetools-lru](ports/cache-policies/cachetools/) | MIT |
| 上限・下限付きの指数バックオフを計算 | [tenacity 9.2.1](https://pypi.org/project/tenacity/9.2.1/) | `tenacity.wait_exponential` | [tenacity-wait](ports/retry-schedules/tenacity/) | Apache-2.0 |

### 日付・テキスト・信号処理

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 年・月・日の相対加算で月末とうるう年に対応 | [python-dateutil 4.0.0](https://pypi.org/project/python-dateutil/4.0.0/) | `dateutil.relativedelta.relativedelta` | [dateutil-shift](ports/calendar-arithmetic/dateutil/) | BSD-3-Clause |
| Unicode文字列の編集距離・ハミング距離を計算 | [textdistance 4.6.3](https://pypi.org/project/textdistance/4.6.3/) | `textdistance.levenshtein / hamming` | [textdistance-edit](ports/string-distance/textdistance/) | MIT |
| 幅・ステップ・補完値を指定して移動窓を生成 | [more-itertools 11.2.1](https://pypi.org/project/more-itertools/11.2.1/) | `more_itertools.windowed` | [more-itertools-window](ports/sequence-windows/more-itertools/) | MIT |
| Markdownの見出し・段落・強調・コードをHTML化 | [mistune 3.4.0](https://pypi.org/project/mistune/3.4.0/) | `mistune.create_markdown` | [mistune-blocks](ports/markdown-rendering/mistune/) | BSD-3-Clause |
| Haarウェーブレットによる1段の近似係数・詳細係数 | [PyWavelets 1.10.0](https://pypi.org/project/PyWavelets/1.10.0/) | `pywt.dwt` | [pywavelets-haar](ports/signal-analysis/pywavelets/) | MIT |

### メッセージング・HTTP・監視

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 上限付きの指数バックオフ | [celery 5.7.0](https://pypi.org/project/celery/5.7.0/) | `celery.utils.time.get_exponential_backoff_interval` | [celery-backoff](ports/task-retries/celery/) | BSD-3-Clause |
| zlib圧縮メッセージの展開 | [kombu 5.7.0](https://pypi.org/project/kombu/5.7.0/) | `kombu.compression.decompress` | [kombu-inflate](ports/message-compression/kombu/) | BSD-3-Clause |
| Redis Clusterのキーからスロット番号を取得 | [redis 8.2.0](https://pypi.org/project/redis/8.2.0/) | `redis.crc.key_slot` | [redis-keyslot](ports/cluster-routing/redis/) | MIT |
| ヒストグラムの累積度数 | [prometheus-client 0.26.0](https://pypi.org/project/prometheus-client/0.26.0/) | `prometheus_client.Histogram.observe` | [prometheus-histogram](ports/monitoring-metrics/prometheus-client/) | Apache-2.0 AND BSD-2-Clause |
| クエリのUTF-8パーセント符号化 | [tornado 6.6.1](https://pypi.org/project/tornado/6.6.1/) | `tornado.escape.url_escape` | [tornado-url-escape](ports/url-encoding/tornado/) | Apache-2.0 |
| HTTP Basic認証ヘッダーの組み立て | [aiohttp 3.14.5](https://pypi.org/project/aiohttp/3.14.5/) | `aiohttp.encode_basic_auth` | [aiohttp-basic-auth](ports/http-auth-encoding/aiohttp/) | Apache-2.0 AND MIT |
| 重複キーに対応する値の一括取得 | [multidict 7.2.1](https://pypi.org/project/multidict/7.2.1/) | `multidict.MultiDict.getall` | [multidict-values](ports/multi-value-maps/multidict/) | Apache-2.0 |

### テキスト・文書・書式

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 英語の序数表記 | [humanize 4.17.0](https://pypi.org/project/humanize/4.17.0/) | `humanize.ordinal` | [humanize-ordinal](ports/number-formatting/humanize/) | MIT |
| クラス名・略語のスネークケース変換 | [inflection 0.5.1](https://pypi.org/project/inflection/0.5.1/) | `inflection.underscore` | [inflection-underscore](ports/identifier-naming/inflection/) | MIT |
| 文字列表からTSVを生成 | [tabulate 0.10.0](https://pypi.org/project/tabulate/0.10.0/) | `tabulate.tabulate` | [tabulate-tsv](ports/table-export/tabulate/) | MIT |
| 差分行を構文トークンに分類 | [Pygments 2.21.0](https://pypi.org/project/Pygments/2.21.0/) | `pygments.lexers.diff.DiffLexer.get_tokens_unprocessed` | [pygments-diff](ports/diff-highlighting/pygments/) | BSD-2-Clause |
| MarkdownのHTML出力用エスケープ | [markdown-it-py 4.3.0](https://pypi.org/project/markdown-it-py/4.3.0/) | `markdown_it.common.utils.escapeHtml` | [markdown-it-escape](ports/markdown-escaping/markdown-it-py/) | MIT |
| Docutilsの文書内アンカー生成 | [docutils 0.23](https://pypi.org/project/docutils/0.23/) | `docutils.nodes.make_id` | [docutils-id](ports/document-anchors/docutils/) | BSD-3-Clause |

### 配列・統計・画像処理

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 1次元配列の反復差分 | [xarray 2026.9.0](https://pypi.org/project/xarray/2026.9.0/) | `xarray.DataArray.diff` | [xarray-diff](ports/array-differences/xarray/) | Apache-2.0 |
| 画像を矩形パッチに分割して平坦化 | [einops 0.8.2](https://pypi.org/project/einops/0.8.2/) | `einops.rearrange` | [einops-patches](ports/array-layout/einops/) | MIT |
| HSL明度を保つRGB彩度調整 | [seaborn 0.13.2](https://pypi.org/project/seaborn/0.13.2/) | `seaborn.desaturate` | [seaborn-desaturate](ports/palette-adjustment/seaborn/) | BSD-3-Clause |
| 時系列回帰用のラグ行列 | [statsmodels 0.15.0](https://pypi.org/project/statsmodels/0.15.0/) | `statsmodels.tsa.tsatools.lagmat` | [statsmodels-lagmat](ports/time-series-design/statsmodels/) | BSD-3-Clause |
| 多次元配列のチャンクサイズを算出 | [dask 2026.11.0](https://pypi.org/project/dask/2026.11.0/) | `dask.array.core.normalize_chunks` | [dask-chunks](ports/array-partitioning/dask/) | BSD-3-Clause |
| メモリ予算の文字列をバイトに換算 | [joblib 1.6.0](https://pypi.org/project/joblib/1.6.0/) | `joblib.disk.memstr_to_bytes` | [joblib-memory](ports/memory-budgets/joblib/) | BSD-3-Clause |
| 浮動小数点画素の強度変換とクリップ | [scikit-image 0.26.0](https://pypi.org/project/scikit-image/0.26.0/) | `skimage.exposure.rescale_intensity` | [skimage-intensity](ports/image-intensity/scikit-image/) | BSD-3-Clause |

### 設定・ファイル・構造化データ

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 一対一の文字列マップの逆引き | [bidict 0.24.1](https://pypi.org/project/bidict/0.24.1/) | `bidict.bidict.inverse` | [bidict-inverse](ports/bidirectional-maps/bidict/) | MPL-2.0 |
| Marshmallowの規則で真偽値フィールドを読み取り | [marshmallow 4.4.0](https://pypi.org/project/marshmallow/4.4.0/) | `marshmallow.fields.Boolean.deserialize` | [marshmallow-boolean](ports/boolean-fields/marshmallow/) | MIT |
| POSIXパスから標準圧縮形式を推定 | [fsspec 2026.9.0](https://pypi.org/project/fsspec/2026.9.0/) | `fsspec.utils.infer_compression` | [fsspec-compression](ports/file-formats/fsspec/) | BSD-3-Clause |
| 文字列フィールドでJSONオブジェクトを安定ソート | [jmespath 1.1.0](https://pypi.org/project/jmespath/1.1.0/) | `jmespath.search (sort_by)` | [jmespath-sort-by](ports/json-ordering/jmespath/) | MIT |
| 暦期間の初日と末日を算出 | [arrow 1.4.0](https://pypi.org/project/arrow/1.4.0/) | `arrow.Arrow.span` | [arrow-span](ports/calendar-periods/arrow/) | Apache-2.0 |
| JSON配列を指定幅で分割 | [boltons 26.2.0](https://pypi.org/project/boltons/26.2.0/) | `boltons.iterutils.chunked` | [boltons-chunked](ports/sequence-chunks/boltons/) | BSD-3-Clause |
| 永続ベクトルへ添字で更新を適用 | [pyrsistent 0.20.0](https://pypi.org/project/pyrsistent/0.20.0/) | `pyrsistent.PVector.set` | [pyrsistent-vector](ports/persistent-sequences/pyrsistent/) | MIT |
| 指定した変数でdotenvのプレースホルダーを展開 | [python-dotenv 1.2.4](https://pypi.org/project/python-dotenv/1.2.4/) | `dotenv.variables.parse_variables` | [dotenv-expand](ports/config-interpolation/python-dotenv/) | BSD-3-Clause |
| ゼロ基準の行列番号をExcelのA1参照に変換 | [xlsxwriter 3.3.5](https://pypi.org/project/xlsxwriter/3.3.5/) | `xlsxwriter.utility.xl_rowcol_to_cell` | [xlsxwriter-cell](ports/spreadsheet-references/xlsxwriter/) | BSD-2-Clause |
| バイト配列をパディングなしのURL-safe Base64に符号化 | [itsdangerous 2.2.0](https://pypi.org/project/itsdangerous/2.2.0/) | `itsdangerous.encoding.base64_encode` | [itsdangerous-base64](ports/url-safe-encoding/itsdangerous/) | BSD-3-Clause |

### 機械学習・音響特徴量

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| GPT-2トークナイザーのバイト・文字変換 | [transformers 4.49.0](https://pypi.org/project/transformers/4.49.0/) | `transformers.models.gpt2.tokenization_gpt2.bytes_to_unicode` | [transformers-byte-alphabet](ports/tokenizer-preprocessing/transformers/) | Apache-2.0 |
| 順序付きテンソルサイズからモデルの分割を計画 | [huggingface-hub 0.36.0](https://pypi.org/project/huggingface-hub/0.36.0/) | `huggingface_hub.split_state_dict_into_shards_factory` | [hf-weight-shards](ports/model-storage/huggingface-hub/) | Apache-2.0 |
| データセット行の連続・交互分割 | [datasets 3.6.0](https://pypi.org/project/datasets/3.6.0/) | `datasets.Dataset.shard` | [datasets-shard](ports/dataset-partitioning/datasets/) | Apache-2.0 |
| 二値分類の感度と特異度の幾何平均 | [imbalanced-learn 0.14.2](https://pypi.org/project/imbalanced-learn/0.14.2/) | `imblearn.metrics.geometric_mean_score` | [imblearn-gmean](ports/imbalanced-metrics/imbalanced-learn/) | MIT |
| 試行履歴から中央値による早期打ち切りを判定 | [optuna 5.1.0](https://pypi.org/project/optuna/5.1.0/) | `optuna.pruners.MedianPruner.prune` | [optuna-median](ports/trial-pruning/optuna/) | MIT |
| 重複するトークン範囲を長い順に整理 | [spacy 3.8.18](https://pypi.org/project/spacy/3.8.18/) | `spacy.util.filter_spans` | [spacy-filter-spans](ports/token-spans/spacy/) | MIT |
| 疎な特徴ベクトルのコサイン類似度 | [gensim 4.4.0](https://pypi.org/project/gensim/4.4.0/) | `gensim.matutils.cossim` | [gensim-cossim](ports/sparse-similarity/gensim/) | LGPL-2.1-only |
| 周波数をSlaney・HTKのメル尺度へ変換 | [librosa 1.0.1](https://pypi.org/project/librosa/1.0.1/) | `librosa.hz_to_mel` | [librosa-mel](ports/audio-frequency/librosa/) | ISC |

### データ・可視化・地理計算

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 方言別にSQL識別子を引用 | [sqlglot 30.35.0](https://pypi.org/project/sqlglot/30.35.0/) | `sqlglot.exp.to_identifier` | [sqlglot-identifiers](ports/sql-identifiers/sqlglot/) | MIT |
| 名前を指定して表の列を抽出・並べ替え | [petl 1.8.0](https://pypi.org/project/petl/1.8.0/) | `petl.cut` | [petl-cut](ports/table-projection/petl/) | MIT |
| Vega-Liteのフィールド短縮記法を解析 | [altair 6.3.0](https://pypi.org/project/altair/6.3.0/) | `altair.utils.parse_shorthand` | [altair-shorthand](ports/chart-encodings/altair/) | BSD-3-Clause |
| RGBカラースケールを補間 | [plotly 7.2.0](https://pypi.org/project/plotly/7.2.0/) | `plotly.colors.sample_colorscale` | [plotly-colorscale](ports/color-interpolation/plotly/) | MIT |
| パレットから等間隔に色を選択 | [bokeh 3.10.2](https://pypi.org/project/bokeh/3.10.2/) | `bokeh.palettes.linear_palette` | [bokeh-linear-palette](ports/palette-sampling/bokeh/) | BSD-3-Clause |
| 入れ子の地図座標から境界を算出 | [folium 1.0.0](https://pypi.org/project/folium/1.0.0/) | `folium.utilities.get_bounds` | [folium-bounds](ports/map-extents/folium/) | MIT |
| 球面上の大円距離を計算 | [geopy 2.5.0](https://pypi.org/project/geopy/2.5.0/) | `geopy.distance.great_circle` | [geopy-great-circle](ports/geographic-distance/geopy/) | MIT |
| 2次元折れ線上の指定距離にある点を取得 | [shapely 2.2.0](https://pypi.org/project/shapely/2.2.0/) | `shapely.line_interpolate_point` | [shapely-interpolate](ports/linear-referencing/shapely/) | BSD-3-Clause |

### Web・インフラ・開発ツール

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| サイトマップXMLとインデックスの項目を抽出 | [Scrapy 2.20.0](https://pypi.org/project/Scrapy/2.20.0/) | `scrapy.utils._sitemap.Sitemap` | [scrapy-sitemap](ports/sitemap-reading/scrapy/) | BSD-3-Clause |
| URLクエリの項目を指定して保持・除去 | [w3lib 2.6.0](https://pypi.org/project/w3lib/2.6.0/) | `w3lib.url.url_query_cleaner` | [w3lib-query-cleaner](ports/query-filtering/w3lib/) | BSD-3-Clause |
| JSONをDynamoDBの属性値形式に変換 | [boto3 1.44.15](https://pypi.org/project/boto3/1.44.15/) | `boto3.dynamodb.types.TypeSerializer.serialize` | [boto3-dynamodb-types](ports/dynamodb-encoding/boto3/) | Apache-2.0 |
| コンテナイメージ参照をリポジトリとタグ・ダイジェストに分解 | [docker 7.2.0](https://pypi.org/project/docker/7.2.0/) | `docker.utils.parse_repository_tag` | [docker-image-reference](ports/container-references/docker/) | Apache-2.0 |
| CPU・メモリのリソース量を正確な十進値へ変換 | [kubernetes 37.0.3](https://pypi.org/project/kubernetes/37.0.3/) | `kubernetes.utils.quantity.parse_quantity` | [kubernetes-quantity](ports/resource-quantities/kubernetes/) | Apache-2.0 |
| 設定辞書を再帰的にマージ | [ansible-core 2.21.6](https://pypi.org/project/ansible-core/2.21.6/) | `ansible.utils.vars.merge_hash` | [ansible-merge](ports/config-merging/ansible-core/) | GPL-3.0-or-later |
| カバレッジの行番号をビットマップに格納 | [coverage 7.18.0](https://pypi.org/project/coverage/7.18.0/) | `coverage.numbits.nums_to_numbits` | [coverage-line-bits](ports/coverage-storage/coverage/) | Apache-2.0 |
| globでドキュメントのパスを絞り込み | [Sphinx 9.1.1](https://pypi.org/project/Sphinx/9.1.1/) | `sphinx.util.matching.patfilter` | [sphinx-path-filter](ports/documentation-paths/sphinx/) | BSD-2-Clause |
| フォーマッターの対象行をソース範囲に収める | [black 26.10.1](https://pypi.org/project/black/26.10.1/) | `black.ranges.sanitized_lines` | [black-line-ranges](ports/formatting-ranges/black/) | MIT |
| 数字を含むimport名を自然順で整列 | [isort 9.0.2](https://pypi.org/project/isort/9.0.2/) | `isort.sorting.naturally` | [isort-natural](ports/import-ordering/isort/) | MIT |

### メディア・ゲーム・XML

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| PCM音声の無音区間を検出 | [pydub 0.25.1](https://pypi.org/project/pydub/0.25.1/) | `pydub.silence.detect_silence` | [pydub-silence](ports/audio-segmentation/pydub/) | MIT |
| ID3のサイズをシンクセーフ整数に符号化 | [mutagen 1.48.1](https://pypi.org/project/mutagen/1.48.1/) | `mutagen.id3.BitPaddedInt.to_str` | [mutagen-syncsafe](ports/audio-tag-integers/mutagen/) | GPL-2.0-or-later |
| チェスの局面から駒の利きマスを列挙 | [chess 1.11.2](https://pypi.org/project/chess/1.11.2/) | `chess.Board.attacks` | [chess-attacks](ports/board-geometry/chess/) | GPL-3.0-or-later |
| XML展開名を名前空間とローカル名に分解 | [lxml 6.2.1](https://pypi.org/project/lxml/6.2.1/) | `lxml.etree.QName` | [lxml-qname](ports/xml-names/lxml/) | BSD-3-Clause |

### 対話環境・開発ワークフロー

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 対話入力を空白・エスケープ・コマンド・引数に分解 | [ipython 9.19.1](https://pypi.org/project/ipython/9.19.1/) | `IPython.core.splitinput.split_user_input` | [ipython-split-input](ports/interactive-input/ipython/) | BSD-3-Clause |
| 整数範囲スライダーの値を検証・補正 | [ipywidgets 8.1.9](https://pypi.org/project/ipywidgets/8.1.9/) | `ipywidgets.IntRangeSlider.value` | [ipywidgets-range](ports/widget-values/ipywidgets/) | BSD-3-Clause |
| ノートブックのテキストを差分管理用の行配列に変換 | [nbformat 5.11.1](https://pypi.org/project/nbformat/5.11.1/) | `nbformat.v4.rwbase.split_lines` | [nbformat-split-lines](ports/notebook-serialization/nbformat/) | BSD-3-Clause |
| 出力ログからANSI制御シーケンスを除去 | [nbconvert 7.17.2](https://pypi.org/project/nbconvert/7.17.2/) | `nbconvert.filters.ansi.strip_ansi` | [nbconvert-strip-ansi](ports/notebook-display/nbconvert/) | BSD-3-Clause |
| 設定セクションを再帰的に上書き | [traitlets 5.16.1](https://pypi.org/project/traitlets/5.16.1/) | `traitlets.config.Config.merge` | [traitlets-config](ports/notebook-configuration/traitlets/) | BSD-3-Clause |
| 進捗表示の経過秒数・残り秒数を書式化 | [tqdm 4.70.1](https://pypi.org/project/tqdm/4.70.1/) | `tqdm.tqdm.format_interval` | [tqdm-interval](ports/progress-timing/tqdm/) | MPL-2.0 AND MIT |
| Poetryのキャレット制約への適合を判定 | [poetry-core 2.5.0](https://pypi.org/project/poetry-core/2.5.0/) | `poetry.core.constraints.version.parse_constraint` | [poetry-caret](ports/dependency-constraints/poetry-core/) | MIT |

### 構造化文書・設定

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| YAMLのスカラーを文字列として読み込み | [PyYAML 6.0.4](https://pypi.org/project/PyYAML/6.0.4/) | `yaml.load_all with BaseLoader` | [pyyaml-base-load](ports/yaml-documents/pyyaml/) | MIT |
| XMLの要素・属性・テキストをJSON化 | [xmltodict 1.0.4](https://pypi.org/project/xmltodict/1.0.4/) | `xmltodict.parse` | [xmltodict-elements](ports/xml-mappings/xmltodict/) | MIT |
| 入れ子のマップの統合とJSON配列の連結 | [deepmerge 4.0.1](https://pypi.org/project/deepmerge/4.0.1/) | `deepmerge.always_merger.merge` | [deepmerge-always](ports/json-merge/deepmerge/) | MIT |
| 明示したキーと添字でJSONをたどる | [glom 25.12.0](https://pypi.org/project/glom/25.12.0/) | `glom.glom with glom.Path` | [glom-path](ports/object-traversal/glom/) | BSD-3-Clause |

### HTTP・接続メタデータ

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| リクエスト上限と期間をレート表記から取得 | [djangorestframework 3.18.3](https://pypi.org/project/djangorestframework/3.18.3/) | `SimpleRateThrottle.parse_rate` | [drf-throttle-rate](ports/request-throttling/djangorestframework/) | BSD-3-Clause |
| WebSocketの終了コードと理由を復号 | [websockets 17.4](https://pypi.org/project/websockets/17.4/) | `websockets.frames.Close.parse` | [websockets-close](ports/connection-metadata/websockets/) | BSD-3-Clause |
| クエリ項目とカンマ区切りの値を復号 | [falcon 4.4.0](https://pypi.org/project/falcon/4.4.0/) | `falcon.uri.parse_query_string` | [falcon-query](ports/http-query-parsing/falcon/) | Apache-2.0 |
| URLパスの拡張子を置換 | [yarl 1.25.1](https://pypi.org/project/yarl/1.25.1/) | `yarl.URL.with_suffix` | [yarl-path-suffix](ports/url-path-editing/yarl/) | Apache-2.0 |
| リソース長からHTTPのバイト範囲を解決 | [bottle 0.13.5](https://pypi.org/project/bottle/0.13.5/) | `bottle.parse_range_header` | [bottle-byte-ranges](ports/download-ranges/bottle/) | MIT |

### 暦・タイムゾーン

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 符号付き期間をiCalendar形式に変換 | [icalendar 7.3.2](https://pypi.org/project/icalendar/7.3.2/) | `icalendar.vDuration.to_ical` | [icalendar-duration](ports/calendar-durations/icalendar/) | BSD-2-Clause |
| 5フィールドのcron式と指定時刻を照合 | [croniter 7.0.0](https://pypi.org/project/croniter/7.0.0/) | `croniter.match` | [croniter-match](ports/cron-schedules/croniter/) | MIT |
| 月内の第n曜日を算出 | [workalendar 17.0.0](https://pypi.org/project/workalendar/17.0.0/) | `workalendar.core.Calendar.get_nth_weekday_in_month` | [workalendar-weekday](ports/month-rules/workalendar/) | MIT |
| UTC時刻から現地時刻とオフセットを取得 | [pytz 2026.6](https://pypi.org/project/pytz/2026.6/) | `pytz.timezone with datetime.astimezone` | [pytz-local-clock](ports/timezone-conversion/pytz/) | MIT |

### 文書レイアウト・画像・MIDI

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| ページ寸法を組版用のポイントに換算 | [reportlab 5.1.2](https://pypi.org/project/reportlab/5.1.2/) | `reportlab.lib.units.toLength` | [reportlab-length](ports/page-measurements/reportlab/) | BSD-3-Clause |
| PDF座標にアフィン変換を順に適用 | [pypdf 7.2.0](https://pypi.org/project/pypdf/7.2.0/) | `pypdf.Transformation.apply_on` | [pypdf-transform](ports/pdf-coordinates/pypdf/) | BSD-3-Clause |
| テキストをWordのランの構成要素に変換 | [python-docx 1.2.0](https://pypi.org/project/python-docx/1.2.0/) | `docx.text.run.Run.text` | [docx-run-content](ports/wordprocessing-text/python-docx/) | MIT |
| 3次ベジェ曲線の外接矩形を計算 | [fonttools 4.69.1](https://pypi.org/project/fonttools/4.69.1/) | `fontTools.misc.bezierTools.calcCubicBounds` | [fonttools-curve-bounds](ports/font-geometry/fonttools/) | MIT |
| 画像の名前付き軸の並べ替えと単位軸の追加 | [tifffile 2026.11.26](https://pypi.org/project/tifffile/2026.11.26/) | `tifffile.transpose_axes` | [tifffile-transpose](ports/image-axis-layout/tifffile/) | BSD-3-Clause |
| MIDIのデルタティックを経過秒に変換 | [mido 1.3.3](https://pypi.org/project/mido/1.3.3/) | `mido.tick2second` | [mido-tick-timing](ports/midi-timing/mido/) | MIT |

### 構文解析・表・木構造

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 括弧で入れ子になった単語列を解析 | [pyparsing 3.3.3](https://pypi.org/project/pyparsing/3.3.3/) | `pyparsing.nested_expr` | [pyparsing-nested](ports/nested-expressions/pyparsing/) | MIT |
| 見出しを含む表データを転置 | [tablib 3.10.0](https://pypi.org/project/tablib/3.10.0/) | `tablib.Dataset.transpose` | [tablib-transpose](ports/tabular-layout/tablib/) | MIT |
| 重複を保持した整列済みの範囲抽出 | [sortedcontainers 2.4.0](https://pypi.org/project/sortedcontainers/2.4.0/) | `sortedcontainers.SortedList.irange` | [sortedcontainers-irange](ports/sorted-ranges/sortedcontainers/) | Apache-2.0 |
| 共通祖先を経由する木の経路を取得 | [anytree 2.13.0](https://pypi.org/project/anytree/2.13.0/) | `anytree.Walker.walk` | [anytree-walk](ports/tree-navigation/anytree/) | Apache-2.0 |

### 開発・パッケージング・端末

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 設定値を真偽値に変換 | [attrs 26.1.0](https://pypi.org/project/attrs/26.1.0/) | `attrs.converters.to_bool` | [attrs-boolean](ports/configuration-values/attrs/) | MIT |
| Unixのアプリ用ディレクトリを解決 | [platformdirs 4.14.9](https://pypi.org/project/platformdirs/4.14.9/) | `platformdirs.unix.Unix` | [platformdirs-user-paths](ports/application-directories/platformdirs/) | MIT |
| ファイル一覧からPythonパッケージを検出 | [setuptools 84.2.1](https://pypi.org/project/setuptools/84.2.1/) | `setuptools.find_packages` | [setuptools-packages](ports/package-discovery/setuptools/) | MIT |
| wheelのRECORD用ハッシュとバイト数を計算 | [wheel 0.48.0](https://pypi.org/project/wheel/0.48.0/) | `wheel.wheelfile.WheelFile.writestr` | [wheel-record-hash](ports/wheel-metadata/wheel/) | MIT |
| 文書ページ間の相対リンクを計算 | [mkdocs 1.6.1](https://pypi.org/project/mkdocs/1.6.1/) | `mkdocs.utils.get_relative_url` | [mkdocs-relative-url](ports/documentation-links/mkdocs/) | BSD-2-Clause |
| Unicode文字位置からカーソルの行と列を求める | [prompt-toolkit 3.0.53](https://pypi.org/project/prompt-toolkit/3.0.53/) | `prompt_toolkit.document.Document.translate_index_to_position` | [prompt-toolkit-position](ports/editor-coordinates/prompt-toolkit/) | BSD-3-Clause |
| RGB色を付けた端末文字列を生成 | [termcolor 3.3.0](https://pypi.org/project/termcolor/3.3.0/) | `termcolor.colored` | [termcolor-rgb](ports/terminal-colors/termcolor/) | MIT |
| GraphvizのDOT識別子を引用処理する | [graphviz 0.21](https://pypi.org/project/graphviz/0.21/) | `graphviz.quoting.quote` | [graphviz-dot-id](ports/graph-labels/graphviz/) | MIT |

### 文書メタデータ・データベース・メッセージング

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| JSONフロントマターと本文を読み取る | [python-frontmatter 1.3.0](https://pypi.org/project/python-frontmatter/1.3.0/) | `frontmatter.parse with JSONHandler` | [frontmatter-json](ports/document-metadata/python-frontmatter/) | MIT |
| 入れ子の文字列フィールドで文書を検索 | [tinydb 4.9.0](https://pypi.org/project/tinydb/4.9.0/) | `tinydb.table.Table.search and Query` | [tinydb-field-search](ports/document-queries/tinydb/) | MIT |
| MongoDBのObjectIdをデコード | [pymongo 4.20.2](https://pypi.org/project/pymongo/4.20.2/) | `bson.ObjectId.generation_time and binary` | [pymongo-objectid](ports/database-identifiers/pymongo/) | Apache-2.0 |
| Kafkaのパーティション選択用にキーをハッシュ | [kafka-python 3.0.13](https://pypi.org/project/kafka-python/3.0.13/) | `kafka.partitioner.default.murmur2` | [kafka-key-hash](ports/message-partitioning/kafka-python/) | Apache-2.0 |
| マルチパートアップロードのチャンクサイズを決める | [s3transfer 0.19.3](https://pypi.org/project/s3transfer/0.19.3/) | `s3transfer.utils.ChunksizeAdjuster.adjust_chunksize` | [s3transfer-chunks](ports/multipart-uploads/s3transfer/) | Apache-2.0 |

### テキスト・色・出版

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 検索用の文字n-gramを生成 | [Whoosh 2.7.4](https://pypi.org/project/Whoosh/2.7.4/) | `whoosh.analysis.NgramTokenizer` | [whoosh-ngrams](ports/search-tokenization/whoosh/) | BSD-2-Clause |
| 曲線引用符と改行コードを正規化 | [ftfy 6.3.1](https://pypi.org/project/ftfy/6.3.1/) | `ftfy.fixes.uncurl_quotes and fix_line_breaks` | [ftfy-typography](ports/unicode-cleanup/ftfy/) | Apache-2.0 |
| 整数を英語の序数に変換 | [inflect 7.6.0](https://pypi.org/project/inflect/7.6.0/) | `inflect.engine.ordinal` | [inflect-ordinal](ports/english-ordinals/inflect/) | MIT |
| 代表的な大文字小文字表記で単語を集計 | [wordcloud 1.9.6](https://pypi.org/project/wordcloud/1.9.6/) | `wordcloud.tokenization.process_tokens` | [wordcloud-frequencies](ports/word-frequencies/wordcloud/) | MIT |
| Unicode文字ごとの端末表示幅を求める | [wcwidth 0.9.5](https://pypi.org/project/wcwidth/0.9.5/) | `wcwidth.wcwidth` | [wcwidth-codepoints](ports/terminal-cell-width/wcwidth/) | MIT |
| CSS3の色名をRGB値に変換 | [webcolors 25.10.0](https://pypi.org/project/webcolors/25.10.0/) | `webcolors.name_to_hex and hex_to_rgb` | [webcolors-css3](ports/css-color-names/webcolors/) | BSD-3-Clause |
| EAN-13のチェックディジットを計算 | [python-barcode 0.16.1](https://pypi.org/project/python-barcode/0.16.1/) | `barcode.EAN13.get_fullcode` | [barcode-ean13](ports/retail-barcodes/python-barcode/) | MIT |
| PowerPointの図形寸法とフォント単位を変換 | [python-pptx 1.0.2](https://pypi.org/project/python-pptx/1.0.2/) | `pptx.util.Emu` | [pptx-length](ports/presentation-units/python-pptx/) | MIT |
| ファイル名を埋め込み整数の値で自然順に整列 | [natsort 8.4.0](https://pypi.org/project/natsort/8.4.0/) | `natsort.natsorted` | [natsort-integers](ports/natural-sorting/natsort/) | MIT |

### 座標・統計・評価

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 地図タイル座標をクアッドキーに変換 | [mercantile 1.2.1](https://pypi.org/project/mercantile/1.2.1/) | `mercantile.quadkey` | [mercantile-quadkey](ports/map-tile-keys/mercantile/) | BSD-3-Clause |
| 2次元アフィン行列で座標を変換 | [affine 3.0.1](https://pypi.org/project/affine/3.0.1/) | `affine.Affine.__matmul__` | [affine-transform](ports/affine-coordinates/affine/) | BSD-3-Clause |
| 直交座標を球面座標に変換 | [astropy 8.0.3](https://pypi.org/project/astropy/8.0.3/) | `astropy.coordinates.cartesian_to_spherical` | [astropy-spherical](ports/astronomical-coordinates/astropy/) | BSD-3-Clause |
| 処置対比の行列を生成 | [patsy 1.0.3](https://pypi.org/project/patsy/1.0.3/) | `patsy.contrasts.Treatment.code_without_intercept` | [patsy-treatment](ports/statistical-contrasts/patsy/) | BSD-2-Clause |
| MultiDiscreteの行動をone-hotベクトルに変換 | [gymnasium 1.4.0](https://pypi.org/project/gymnasium/1.4.0/) | `gymnasium.spaces.utils.flatten` | [gymnasium-multidiscrete](ports/reinforcement-learning-spaces/gymnasium/) | MIT |
| 要約をROUGE-Lで評価 | [rouge-score 0.1.2](https://pypi.org/project/rouge-score/0.1.2/) | `rouge_score.rouge_scorer.RougeScorer.score` | [rouge-l-score](ports/summary-evaluation/rouge-score/) | Apache-2.0 |
| 音声認識の単語誤り率を計算 | [jiwer 4.0.0](https://pypi.org/project/jiwer/4.0.0/) | `jiwer.wer` | [jiwer-word-error](ports/speech-evaluation/jiwer/) | Apache-2.0 |
| グラフの分割に対するモジュラリティを計算 | [python-louvain 0.16](https://pypi.org/project/python-louvain/0.16/) | `community.modularity` | [louvain-modularity](ports/community-analysis/python-louvain/) | BSD-3-Clause |

### 設定・プラグイン・パッケージ検索

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 文字列設定マップの変更点を抽出 | [deepdiff 9.2.1](https://pypi.org/project/deepdiff/9.2.1/) | `deepdiff.DeepDiff` | [deepdiff-string-map](ports/configuration-differences/deepdiff/) | MIT |
| 同期プラグインフックの呼び出し順を決定 | [pluggy 1.7.0](https://pypi.org/project/pluggy/1.7.0/) | `pluggy.PluginManager.hook` | [pluggy-hook-order](ports/plugin-dispatch/pluggy/) | MIT |
| pipのプロジェクト別インデックスURLを生成 | [pip 26.3](https://pypi.org/project/pip/26.3/) | `pip._internal.models.search_scope.SearchScope.get_index_urls_locations` | [pip-index-locations](ports/package-index-urls/pip/) | MIT |
| 区切り文字付きの設定値をリストに変換 | [python-decouple 3.8](https://pypi.org/project/python-decouple/3.8/) | `decouple.Csv` | [decouple-csv](ports/configuration-lists/python-decouple/) | MIT |
| ファイルパスをベース名の除外規則と照合 | [pathspec 1.1.1](https://pypi.org/project/pathspec/1.1.1/) | `pathspec.PathSpec.from_lines and match_file` | [pathspec-ignore](ports/ignore-patterns/pathspec/) | MPL-2.0 |

### レコード処理・SQLクエリ

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 改行区切りのJSONレコードを読み取る | [jsonlines 4.0.0](https://pypi.org/project/jsonlines/4.0.0/) | `jsonlines.Reader.iter` | [jsonlines-read](ports/newline-delimited-json/jsonlines/) | BSD-3-Clause |
| ijson形式のプレフィックスでJSON値を抽出 | [ijson 3.6.0](https://pypi.org/project/ijson/3.6.0/) | `ijson.items` | [ijson-items](ports/json-item-selection/ijson/) | BSD-3-Clause AND ISC |
| 設定ツリーをドット区切りパスで参照 | [omegaconf 2.4.0](https://pypi.org/project/omegaconf/2.4.0/) | `omegaconf.OmegaConf.select` | [omegaconf-select](ports/configuration-selection/omegaconf/) | BSD-3-Clause |
| 引用されたSQL識別子から実名・親名・別名を抽出 | [sqlparse 0.6.1](https://pypi.org/project/sqlparse/0.6.1/) | `sqlparse.sql.Identifier.get_real_name, get_parent_name and get_alias` | [sqlparse-identifier](ports/sql-identifiers/sqlparse/) | BSD-3-Clause |
| IN条件で行を抽出して名前順に整列 | [peewee 4.5.3](https://pypi.org/project/peewee/4.5.3/) | `peewee.Model.select, Field.in_ and order_by` | [peewee-membership](ports/relational-filtering/peewee/) | MIT |

### プロトコル符号化・暦・容量表記

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 最終更新日時からキャッシュ期限を計算 | [CacheControl 0.15.0](https://pypi.org/project/CacheControl/0.15.0/) | `cachecontrol.heuristics.LastModified.update_headers` | [cachecontrol-expiry](ports/http-cache-freshness/cachecontrol/) | Apache-2.0 |
| HPACKのプレフィックス付き整数を符号化 | [hpack 4.2.0](https://pypi.org/project/hpack/4.2.0/) | `hpack.hpack.encode_integer` | [hpack-integer](ports/header-integer-encoding/hpack/) | MIT |
| HTTP/2のSETTINGSフレームをシリアライズ | [hyperframe 6.1.0](https://pypi.org/project/hyperframe/6.1.0/) | `hyperframe.frame.SettingsFrame.serialize` | [hyperframe-settings](ports/http2-settings/hyperframe/) | MIT |
| 暦期間の開始日と終了日を求める | [pendulum 3.3.0](https://pypi.org/project/pendulum/3.3.0/) | `pendulum.Date.first_of and last_of` | [pendulum-period](ports/calendar-boundaries/pendulum/) | MIT |
| 指定した営業日数だけ日付を進める・戻す | [holidays 0.109](https://pypi.org/project/holidays/0.109/) | `holidays.HolidayBase.get_nth_working_day` | [holidays-working-day](ports/business-calendars/holidays/) | MIT |
| 10進・2進のデータ容量表記をバイトに変換 | [humanfriendly 10.0](https://pypi.org/project/humanfriendly/10.0/) | `humanfriendly.parse_size` | [humanfriendly-bytes](ports/storage-units/humanfriendly/) | MIT |

### 言語処理・検索・メディア

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 整数を英語の基数詞に変換 | [num2words 0.5.14](https://pypi.org/project/num2words/0.5.14/) | `num2words.num2words` | [num2words-english](ports/number-spelling/num2words/) | LGPL-2.1-or-later |
| Markdown見出しの一意なアンカーを生成 | [Markdown 3.11.4](https://pypi.org/project/Markdown/3.11.4/) | `markdown.extensions.toc.slugify and unique` | [markdown-heading-ids](ports/document-anchors/markdown/) | BSD-3-Clause |
| 文字列のあいまい一致スコアを計算 | [fuzzywuzzy 0.18.0](https://pypi.org/project/fuzzywuzzy/0.18.0/) | `fuzzywuzzy.fuzz.ratio` | [fuzzywuzzy-ratio](ports/approximate-string-matching/fuzzywuzzy/) | GPL-2.0-only |
| トークン化した文書をBM25 Okapiで採点 | [rank-bm25 0.2.2](https://pypi.org/project/rank-bm25/0.2.2/) | `rank_bm25.BM25Okapi.get_scores` | [bm25-okapi](ports/document-ranking/rank-bm25/) | Apache-2.0 |
| MIDI音高を音名と周波数に変換 | [pretty-midi 0.2.11.post0](https://pypi.org/project/pretty-midi/0.2.11.post0/) | `pretty_midi.note_number_to_name and note_number_to_hz` | [pretty-midi-pitch](ports/musical-pitch/pretty-midi/) | MIT |
| sRGBを線形光の値に変換 | [colour-science 0.4.7](https://pypi.org/project/colour-science/0.4.7/) | `colour.models.eotf_sRGB` | [colour-srgb-linear](ports/color-transfer-functions/colour-science/) | BSD-3-Clause |

### 計測・配列・シミュレーション

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 絶対温度・摂氏・華氏を相互変換 | [Pint 0.26.2](https://pypi.org/project/Pint/0.26.2/) | `pint.Quantity.to` | [pint-temperature](ports/temperature-units/pint/) | BSD-3-Clause |
| 線形結合で不確かさを伝播させる | [uncertainties 3.2.3](https://pypi.org/project/uncertainties/3.2.3/) | `uncertainties.ufloat, nominal_value and std_dev` | [uncertainties-linear](ports/uncertainty-propagation/uncertainties/) | BSD-3-Clause |
| Kaplan–Meier生存曲線を推定 | [lifelines 0.30.3](https://pypi.org/project/lifelines/0.30.3/) | `lifelines.KaplanMeierFitter.fit` | [lifelines-km](ports/survival-analysis/lifelines/) | MIT |
| DICOMのモダリティ変換を画素値に適用 | [pydicom 3.0.2](https://pypi.org/project/pydicom/3.0.2/) | `pydicom.pixels.apply_rescale` | [pydicom-rescale](ports/image-intensity-scaling/pydicom/) | MIT |
| Zarr配列のチャンクキーを符号化 | [zarr 3.4.2](https://pypi.org/project/zarr/3.4.2/) | `zarr.core.chunk_key_encodings.DefaultChunkKeyEncoding and V2ChunkKeyEncoding` | [zarr-chunk-keys](ports/chunk-key-encoding/zarr/) | MIT |
| 3次元メッシュの三角形面積を求める | [trimesh 5.2.2](https://pypi.org/project/trimesh/5.2.2/) | `trimesh.triangles.area` | [trimesh-triangle-area](ports/mesh-measurement/trimesh/) | MIT |
| 3次ベジェ曲線上の座標を求める | [svgpathtools 1.8.0](https://pypi.org/project/svgpathtools/1.8.0/) | `svgpathtools.CubicBezier.point` | [svgpathtools-cubic](ports/bezier-sampling/svgpathtools/) | MIT |
| 先着順の資源待ち行列をシミュレーション | [simpy 4.1.2](https://pypi.org/project/simpy/4.1.2/) | `simpy.Resource.request and Environment.timeout` | [simpy-resource](ports/queue-simulation/simpy/) | MIT |

### スケジュール・検証・リソースAPI

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 等間隔トリガーの次回実行時刻を計算 | [APScheduler 3.11.3](https://pypi.org/project/APScheduler/3.11.3/) | `apscheduler.triggers.interval.IntervalTrigger.get_next_fire_time` | [apscheduler-interval](ports/interval-scheduling/apscheduler/) | MIT |
| 整数フィールドの規則でレコードを検証 | [Cerberus 1.3.8](https://pypi.org/project/Cerberus/1.3.8/) | `cerberus.Validator.validate` | [cerberus-integer-schema](ports/record-constraints/cerberus/) | ISC |
| TOMLの基本文字列を引用形式に変換 | [tomlkit 0.15.3](https://pypi.org/project/tomlkit/0.15.3/) | `tomlkit.string and String.as_string` | [tomlkit-basic-string](ports/toml-string-formatting/tomlkit/) | MIT |
| Google APIのリソース名を展開 | [google-api-core 2.44.0](https://pypi.org/project/google-api-core/2.44.0/) | `google.api_core.path_template.expand` | [google-resource-path](ports/cloud-resource-names/google-api-core/) | Apache-2.0 |
| マルチパートのフォーム項目をシリアライズ | [requests-toolbelt 1.0.0](https://pypi.org/project/requests-toolbelt/1.0.0/) | `requests_toolbelt.multipart.encoder.MultipartEncoder.to_string` | [toolbelt-multipart](ports/multipart-form-encoding/requests-toolbelt/) | Apache-2.0 |

### 通信プロトコル・バイナリ表現

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| HTTP/2の受信ウィンドウ更新量を計算 | [h2 4.4.1](https://pypi.org/project/h2/4.4.1/) | `h2.windows.WindowManager` | [h2-window-updates](ports/http2-flow-control/h2/) | MIT |
| AMQPの配送確認データを符号化 | [pika 1.5.0](https://pypi.org/project/pika/1.5.0/) | `pika.spec.Basic.Ack.encode` | [pika-basic-ack](ports/amqp-delivery-acknowledgment/pika/) | BSD-3-Clause |
| スカラー値と配列をMessagePackに符号化 | [msgpack 1.2.4](https://pypi.org/project/msgpack/1.2.4/) | `msgpack.packb` | [msgpack-pack](ports/messagepack-encoding/msgpack/) | Apache-2.0 |
| 型付きAvroレコードをバイナリに符号化 | [avro 1.12.2](https://pypi.org/project/avro/1.12.2/) | `avro.io.DatumWriter.write` | [avro-record](ports/avro-binary-records/avro/) | Apache-2.0 |
| 符号付き・符号なしの整数ビットフィールドを詰める | [bitstring 5.0.0](https://pypi.org/project/bitstring/5.0.0/) | `bitstring.pack` | [bitstring-pack](ports/bit-field-packing/bitstring/) | MIT |
| バイト列をBase58Checkに符号化 | [base58 2.1.1](https://pypi.org/project/base58/2.1.1/) | `base58.b58encode_check` | [base58-check](ports/base58check-encoding/base58/) | MIT |

### テキスト・木構造・言語評価

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| Unicode文字列をASCII表記に変換 | [Unidecode 1.4.0](https://pypi.org/project/Unidecode/1.4.0/) | `unidecode.unidecode` | [unidecode-ascii](ports/text-transliteration/unidecode/) | GPL-2.0-or-later |
| 見出し行を持つASCII表を描画 | [terminaltables 3.1.10](https://pypi.org/project/terminaltables/3.1.10/) | `terminaltables.AsciiTable.table` | [terminaltables-ascii](ports/terminal-table-layout/terminaltables/) | MIT |
| 木の根から各葉までの経路を列挙 | [treelib 1.8.0](https://pypi.org/project/treelib/1.8.0/) | `treelib.Tree.paths_to_leaves` | [treelib-leaf-paths](ports/hierarchy-paths/treelib/) | Apache-2.0 |
| 翻訳候補を文単位のBLEUで評価 | [sacrebleu 2.6.0](https://pypi.org/project/sacrebleu/2.6.0/) | `sacrebleu.sentence_bleu` | [sacrebleu-sentence](ports/translation-evaluation/sacrebleu/) | Apache-2.0 |
| BIO・IOBESラベル列からスパンを抽出 | [seqeval 1.2.2](https://pypi.org/project/seqeval/1.2.2/) | `seqeval.metrics.sequence_labeling.get_entities` | [seqeval-entities](ports/sequence-labeling/seqeval/) | MIT |
| 発音記号列から韻と強勢パターンを取得 | [pronouncing 0.3.0](https://pypi.org/project/pronouncing/0.3.0/) | `pronouncing.rhyming_part and stresses` | [pronouncing-rhyme](ports/phonetic-rhymes/pronouncing/) | MIT |

### 地理座標・系列・メディア処理

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 地理座標をジオハッシュに変換し範囲を求める | [geohash2 1.1](https://pypi.org/project/geohash2/1.1/) | `geohash2.encode and decode_exactly` | [geohash2-cell](ports/geographic-cell-encoding/geohash2/) | AGPL-3.0-or-later |
| 地理座標の経路をポリラインに符号化 | [polyline 2.0.5](https://pypi.org/project/polyline/2.0.5/) | `polyline.encode` | [polyline-encode](ports/route-encoding/polyline/) | MIT |
| 長さの異なる整数系列をパディング・切り詰めする | [keras 3.15.1](https://pypi.org/project/keras/3.15.1/) | `keras.utils.pad_sequences` | [keras-pad-sequences](ports/sequence-padding/keras/) | Apache-2.0 |
| 正規化した浮動小数点画素を整数化 | [imageio 2.38.2](https://pypi.org/project/imageio/2.38.2/) | `imageio.core.util.image_as_uint` | [imageio-quantize](ports/image-quantization/imageio/) | BSD-2-Clause |
| 和音に含まれる音程クラスを数える | [music21 10.5.2](https://pypi.org/project/music21/10.5.2/) | `music21.chord.Chord.intervalVector` | [music21-interval-vector](ports/chord-analysis/music21/) | BSD-3-Clause |

### 数値解析・時系列

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 標本の自己相関を推定 | [emcee 3.1.6](https://pypi.org/project/emcee/3.1.6/) | `emcee.autocorr.function_1d` | [emcee-autocorrelation](ports/autocorrelation-estimation/emcee/) | MIT |
| 1変数のカルマンモデルで観測値を更新 | [filterpy 2.0.0](https://pypi.org/project/filterpy/2.0.0/) | `filterpy.kalman.predict and update` | [filterpy-kalman](ports/kalman-filtering/filterpy/) | MIT |
| 三角形のファジー所属度を計算 | [scikit-fuzzy 0.5.0](https://pypi.org/project/scikit-fuzzy/0.5.0/) | `skfuzzy.trimf` | [skfuzzy-triangle](ports/fuzzy-membership/scikit-fuzzy/) | BSD-3-Clause |
| 動的時間伸縮法で時系列間の距離を計算 | [tslearn 0.10.0](https://pypi.org/project/tslearn/0.10.0/) | `tslearn.metrics.dtw` | [tslearn-dtw](ports/time-series-alignment/tslearn/) | BSD-2-Clause |
| 面積で正規化したガウス型の線形状を計算 | [lmfit 1.3.4](https://pypi.org/project/lmfit/1.3.4/) | `lmfit.lineshapes.gaussian` | [lmfit-gaussian](ports/spectral-line-shapes/lmfit/) | BSD-3-Clause |

### レコード・ワークフロー・Gitオブジェクト

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 文字列フィールドごとにレコードを分類 | [pydash 8.1.0](https://pypi.org/project/pydash/8.1.0/) | `pydash.group_by` | [pydash-group](ports/record-grouping/pydash/) | MIT |
| ワークフローの日付をISO週の区間に変換 | [luigi 3.8.1](https://pypi.org/project/luigi/3.8.1/) | `luigi.date_interval.Week.from_date` | [luigi-iso-week](ports/workflow-date-intervals/luigi/) | Apache-2.0 |
| Git blobのオブジェクトIDを計算 | [dulwich 1.2.22](https://pypi.org/project/dulwich/1.2.22/) | `dulwich.objects.Blob.from_string and Blob.id` | [dulwich-blob-id](ports/git-object-identifiers/dulwich/) | Apache-2.0 OR GPL-2.0-or-later |

### 開発ツールと構造化データ

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| Pythonインタープリタの指定を解析 | [virtualenv 20.30.0](https://pypi.org/project/virtualenv/20.30.0/) | `virtualenv.discovery.py_spec.PythonSpec.from_string_spec` | [virtualenv-interpreter-spec](ports/interpreter-discovery/virtualenv/) | MIT |
| Pythonのエントリーポイントを構成要素に分解 | [importlib-metadata 10.2.0](https://pypi.org/project/importlib-metadata/10.2.0/) | `importlib_metadata.EntryPoint.module, attr and extras` | [entrypoint-components](ports/plugin-entry-points/importlib-metadata/) | Apache-2.0 |
| セマンティックバージョンを繰り上げる | [semver 3.2.0](https://pypi.org/project/semver/3.2.0/) | `semver.Version.bump_major, bump_minor and bump_patch` | [semver-bump](ports/version-increments/semver/) | BSD-3-Clause |
| mypyのファイル単位ディレクティブと行番号を抽出 | [mypy 2.4.1](https://pypi.org/project/mypy/2.4.1/) | `mypy.util.get_mypy_comments` | [mypy-file-directives](ports/type-checker-configuration/mypy/) | MIT |
| ファイル別のlint除外コードを解析 | [flake8 7.5.0](https://pypi.org/project/flake8/7.5.0/) | `flake8.utils.parse_files_to_codes_mapping` | [flake8-file-codes](ports/lint-configuration/flake8/) | MIT |
| セクション付きINI設定を読み取る | [iniconfig 2.3.1](https://pypi.org/project/iniconfig/2.3.1/) | `iniconfig.IniConfig` | [iniconfig-sections](ports/ini-configuration/iniconfig/) | MIT |
| 文字列マップの差分操作を求める | [dictdiffer 0.10.0](https://pypi.org/project/dictdiffer/0.10.0/) | `dictdiffer.diff` | [dictdiffer-map-operations](ports/mapping-deltas/dictdiffer/) | MIT |
| パスの区間パターンでJSON値を検索 | [dpath 2.2.0](https://pypi.org/project/dpath/2.2.0/) | `dpath.search` | [dpath-search](ports/document-path-matching/dpath/) | MIT |
| 数値設定を任意の上下限に丸める | [voluptuous 0.16.0](https://pypi.org/project/voluptuous/0.16.0/) | `voluptuous.Clamp` | [voluptuous-clamp](ports/schema-coercion/voluptuous/) | BSD-3-Clause |
| ペアを整数タプルの列に型変換 | [cattrs 26.2.1](https://pypi.org/project/cattrs/26.2.1/) | `cattrs.structure` | [cattrs-typed-pairs](ports/typed-data-conversion/cattrs/) | MIT |

### 通信・イベント・キャッシュ

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| HTTP/1.1のチャンク応答を符号化 | [h11 0.16.0](https://pypi.org/project/h11/0.16.0/) | `h11.Connection.send` | [h11-chunked-response](ports/http-response-framing/h11/) | MIT |
| HTTP URLをトランスポート用の要素に分解 | [httpcore 1.0.9](https://pypi.org/project/httpcore/1.0.9/) | `httpcore.URL` | [httpcore-url-parts](ports/http-targets/httpcore/) | BSD-3-Clause |
| HTTPの単一バイト範囲を解決 | [WebOb 1.8.11](https://pypi.org/project/WebOb/1.8.11/) | `webob.byterange.Range.content_range` | [webob-content-range](ports/http-content-ranges/webob/) | MIT |
| 文字列のレート制限と期間を解析 | [limits 5.8.0](https://pypi.org/project/limits/5.8.0/) | `limits.util.parse_many` | [limits-rate-spec](ports/rate-limit-configuration/limits/) | MIT |
| 上限付き指数バックオフの待ち時間を生成 | [backoff 2.2.1](https://pypi.org/project/backoff/2.2.1/) | `backoff.expo` | [backoff-exponential](ports/retry-intervals/backoff/) | MIT |
| 送信元に対応するシグナル購読者を抽出 | [blinker 1.9.0](https://pypi.org/project/blinker/1.9.0/) | `blinker.Signal.receivers_for` | [blinker-subscribers](ports/signal-dispatch/blinker/) | MIT |
| AWS Glacier形式のSHA-256ツリーハッシュを計算 | [botocore 1.44.16](https://pypi.org/project/botocore/1.44.16/) | `botocore.utils.calculate_tree_hash` | [botocore-tree-hash](ports/multipart-integrity/botocore/) | Apache-2.0 |
| 長さ制限付き両端キューの操作を再現 | [diskcache 5.6.3](https://pypi.org/project/diskcache/5.6.3/) | `diskcache.Deque` | [diskcache-deque](ports/bounded-queues/diskcache/) | Apache-2.0 |
| 絶対DNS名を非圧縮形式で符号化 | [dnspython 2.9.2](https://pypi.org/project/dnspython/2.9.2/) | `dns.name.from_text and Name.to_wire` | [dns-wire-name](ports/dns-name-encoding/dnspython/) | ISC |
| WHATWGの文字コードラベルを解決 | [webencodings 0.6.1](https://pypi.org/project/webencodings/0.6.1/) | `webencodings.lookup` | [webencodings-label](ports/encoding-labels/webencodings/) | BSD-3-Clause |

### ファイル形式とバイナリ符号化

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| Excelの日付シリアル値を日時に変換 | [xlrd 2.0.2](https://pypi.org/project/xlrd/2.0.2/) | `xlrd.xldate.xldate_as_datetime` | [xlrd-serial-date](ports/spreadsheet-dates/xlrd/) | BSD-3-Clause |
| Excelのセル番地をA1形式に変換 | [xlwt 1.3.0](https://pypi.org/project/xlwt/1.3.0/) | `xlwt.Utils.rowcol_to_cell` | [xlwt-cell-address](ports/spreadsheet-addresses/xlwt/) | LGPL-2.1-or-later |
| OpenDocument段落のテキストを抽出 | [odfpy 1.4.1](https://pypi.org/project/odfpy/1.4.1/) | `odf.teletype.extractText` | [odfpy-paragraph-text](ports/document-text/odfpy/) | GPL-2.0-or-later |
| 正規化CBORのバイト列を生成 | [cbor2 5.9.0](https://pypi.org/project/cbor2/5.9.0/) | `cbor2.dumps` | [cbor2-canonical-bytes](ports/binary-serialization/cbor2/) | MIT |
| キー順にbencodeを符号化 | [bencodepy 0.9.5](https://pypi.org/project/bencodepy/0.9.5/) | `bencodepy.encode` | [bencodepy-encode](ports/binary-serialization/bencodepy/) | GPL-2.0-only |
| 長さ付きUTF-8文字列配列を符号化 | [construct 2.10.70](https://pypi.org/project/construct/2.10.70/) | `construct.PrefixedArray` | [construct-prefixed-strings](ports/binary-layout/construct/) | MIT |
| ASN.1オブジェクト識別子をDERに符号化 | [pyasn1 0.6.5](https://pypi.org/project/pyasn1/0.6.5/) | `pyasn1.codec.der.encoder.encode` | [pyasn1-der-oid](ports/asn1-encoding/pyasn1/) | BSD-2-Clause |
| CRC-16とCRC-32の検査値を計算 | [crccheck 1.3.1](https://pypi.org/project/crccheck/1.3.1/) | `crccheck.crc` | [crccheck-checksum](ports/checksums/crccheck/) | MIT |
| PNG・GIFヘッダーから寸法を取得 | [imagesize 2.0.1](https://pypi.org/project/imagesize/2.0.1/) | `imagesize.get` | [imagesize-header-dimensions](ports/image-metadata/imagesize/) | MIT |
| EXIFのUserCommentを符号化 | [piexif 1.1.3](https://pypi.org/project/piexif/1.1.3/) | `piexif.helper.UserComment.dump` | [piexif-user-comment](ports/image-metadata/piexif/) | MIT |

### ドキュメントと言語処理

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| Google形式の引数ドキュメントを解析 | [docstring-parser 0.18.0](https://pypi.org/project/docstring-parser/0.18.0/) | `docstring_parser.parse` | [docstring-google-args](ports/documentation/docstring-parser/) | MIT |
| Mustacheのエスケープ付き・生の変数を展開 | [pystache 0.6.8](https://pypi.org/project/pystache/0.6.8/) | `pystache.render` | [pystache-interpolate](ports/template-rendering/pystache/) | MIT |
| ASCII単語のスラッグを生成 | [python-slugify 9.2.0](https://pypi.org/project/python-slugify/9.2.0/) | `slugify.slugify` | [slugify-ascii-words](ports/text-normalization/python-slugify/) | MIT |
| 英語の小文字の単語列をタイトルケースに変換 | [titlecase 2.4.1](https://pypi.org/project/titlecase/2.4.1/) | `titlecase.titlecase` | [titlecase-words](ports/text-normalization/titlecase/) | MIT |
| ISO 3166コードから国名を取得 | [pycountry 26.2.16](https://pypi.org/project/pycountry/26.2.16/) | `pycountry.countries.get` | [pycountry-country-name](ports/country-codes/pycountry/) | LGPL-2.1-only |
| 絵文字から英語ショートコードを取得 | [emoji 2.16.0](https://pypi.org/project/emoji/2.16.0/) | `emoji.demojize` | [emoji-english-name](ports/unicode-emoji/emoji/) | BSD-3-Clause AND Unicode-3.0 |
| 挿入と削除による編集距離を計算 | [rapidfuzz 3.14.6](https://pypi.org/project/rapidfuzz/3.14.6/) | `rapidfuzz.distance.Indel.distance` | [rapidfuzz-indel-distance](ports/string-distance/rapidfuzz/) | MIT |
| 言語・用字系・地域タグを正規化 | [langcodes 3.5.1](https://pypi.org/project/langcodes/3.5.1/) | `langcodes.standardize_tag` | [langcodes-standard-tag](ports/language-tags/langcodes/) | MIT AND Unicode-3.0 |
| MarkdownのATX見出しレベルを抽出 | [mistletoe 1.6.0](https://pypi.org/project/mistletoe/1.6.0/) | `mistletoe.Document` | [mistletoe-heading-levels](ports/markdown-structure/mistletoe/) | MIT |
| SubRipの字幕タイムスタンプを生成 | [pysubs2 1.9.1](https://pypi.org/project/pysubs2/1.9.1/) | `pysubs2.formats.subrip.SubripFormat.ms_to_timestamp` | [pysubs2-srt-time](ports/subtitle-timing/pysubs2/) | MIT |

### 最適化・統計・機械学習

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 安定した対数ソフトマックスを計算 | [jax 0.12.1](https://pypi.org/project/jax/0.12.1/) | `jax.nn.log_softmax` | [jax-log-softmax](ports/neural-network-functions/jax/) | Apache-2.0 |
| Adamのスカラー更新量を順に計算 | [optax 0.2.9](https://pypi.org/project/optax/0.2.9/) | `optax.adam` | [optax-adam-updates](ports/optimization/optax/) | Apache-2.0 |
| 多項式の導関数を評価 | [autograd 1.9.1](https://pypi.org/project/autograd/1.9.1/) | `autograd.grad` | [autograd-polynomial-gradient](ports/differentiation/autograd/) | MIT |
| カテゴリHMMの観測列の対数尤度を計算 | [hmmlearn 0.3.3](https://pypi.org/project/hmmlearn/0.3.3/) | `hmmlearn.hmm.CategoricalHMM.score` | [hmmlearn-log-likelihood](ports/hidden-markov-models/hmmlearn/) | BSD-3-Clause |
| 時系列の変化量と交差回数を算出 | [tsfresh 0.21.2](https://pypi.org/project/tsfresh/0.21.2/) | `tsfresh.feature_extraction.feature_calculators` | [tsfresh-series-features](ports/time-series-features/tsfresh/) | MIT |
| 区間の二乗誤差コストを計算 | [ruptures 1.1.10](https://pypi.org/project/ruptures/1.1.10/) | `ruptures.costs.CostL2.error` | [ruptures-l2-cost](ports/change-point-detection/ruptures/) | BSD-2-Clause |
| ペア比較のp値行列を有意記号に変換 | [scikit-posthocs 0.18.0](https://pypi.org/project/scikit-posthocs/0.18.0/) | `scikit_posthocs.sign_table` | [posthocs-significance-table](ports/statistical-testing/scikit-posthocs/) | MIT |
| アンサンブル予測のCRPSを算出 | [properscoring 0.1](https://pypi.org/project/properscoring/0.1/) | `properscoring.crps_ensemble` | [properscoring-ensemble-crps](ports/forecast-evaluation/properscoring/) | Apache-2.0 |
| 中央絶対偏差による外れ値スコアを算出 | [pyod 3.6.9](https://pypi.org/project/pyod/3.6.9/) | `pyod.models.mad.MAD.fit` | [pyod-mad-scores](ports/outlier-detection/pyod/) | BSD-2-Clause |
| 取引データから頻出アイテム集合を抽出 | [mlxtend 0.25.0](https://pypi.org/project/mlxtend/0.25.0/) | `mlxtend.frequent_patterns.apriori` | [mlxtend-frequent-itemsets](ports/association-rules/mlxtend/) | BSD-3-Clause |

### 幾何・グラフィックス・メディア

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 軸角表現を回転行列に変換 | [pytransform3d 3.18.0](https://pypi.org/project/pytransform3d/3.18.0/) | `pytransform3d.rotations.matrix_from_axis_angle` | [pytransform3d-axis-angle](ports/rotation-geometry/pytransform3d/) | BSD-3-Clause |
| 球面上の測地距離を計算 | [geographiclib 2.1](https://pypi.org/project/geographiclib/2.1/) | `geographiclib.geodesic.Geodesic.Inverse` | [geographiclib-spherical-distance](ports/geodesy/geographiclib/) | MIT |
| UTMゾーンと緯度帯を判定 | [utm 0.9.0](https://pypi.org/project/utm/0.9.0/) | `utm.latlon_to_zone_number / latitude_to_zone_letter` | [utm-zone](ports/geodesy/utm/) | MIT |
| 地理的範囲をラスタの読取窓に変換 | [rasterio 1.5.2](https://pypi.org/project/rasterio/1.5.2/) | `rasterio.windows.from_bounds` | [rasterio-bounds-window](ports/raster-geography/rasterio/) | BSD-3-Clause |
| CIE76色差を計算 | [colormath 3.0.0](https://pypi.org/project/colormath/3.0.0/) | `colormath.color_diff_matrix.delta_e_cie1976` | [colormath-delta-e](ports/color-science/colormath/) | BSD-3-Clause |
| 区分線形のRGBAカラーランプを補間 | [branca 0.8.2](https://pypi.org/project/branca/0.8.2/) | `branca.colormap.LinearColormap.rgba_bytes_tuple` | [branca-color-ramp](ports/color-scales/branca/) | MIT |
| SVGのポリライン要素を生成 | [svgwrite 1.4.3](https://pypi.org/project/svgwrite/1.4.3/) | `svgwrite.shapes.Polyline.tostring` | [svgwrite-polyline](ports/vector-graphics/svgwrite/) | MIT |
| 周波数をMIDIチューニングの3バイト値に変換 | [MIDIUtil 1.2.1](https://pypi.org/project/MIDIUtil/1.2.1/) | `midiutil.MidiFile.frequencyTransform` | [midiutil-tuning-bytes](ports/music-tuning/midiutil/) | MIT |
| インターリーブ形式の符号付きPCM16音声を生成 | [soundfile 0.14.0](https://pypi.org/project/soundfile/0.14.0/) | `soundfile.write` | [soundfile-pcm16-bytes](ports/audio-encoding/soundfile/) | BSD-3-Clause |
| 標準的なアニメーションのイージング曲線を評価 | [pytweening 1.2.0](https://pypi.org/project/pytweening/1.2.0/) | `pytweening easing functions` | [pytweening-easing](ports/animation-curves/pytweening/) | MIT |

### CLI・ファイル名・表

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| CLIコマンド名を生成 | [typer 0.29.3](https://pypi.org/project/typer/0.29.3/) | `typer.main.get_command_name` | [typer-command-name](ports/developer-utilities/typer/) | MIT |
| スクリプトヘッダーの実行パスを引用 | [distlib 0.4.4](https://pypi.org/project/distlib/0.4.4/) | `distlib.scripts.enquote_executable` | [distlib-quote-executable](ports/developer-utilities/distlib/) | PSF-2.0 |
| 依存グラフを実行順の層に分割 | [toposort 1.10](https://pypi.org/project/toposort/1.10/) | `toposort.toposort` | [toposort-dependency-layers](ports/developer-utilities/toposort/) | Apache-2.0 |
| ワイルドカードで名前を選択 | [wcmatch 12.0.4](https://pypi.org/project/wcmatch/12.0.4/) | `wcmatch.fnmatch.filter` | [wcmatch-wildcard-select](ports/developer-utilities/wcmatch/) | MIT |
| Linux用のファイル名を整形 | [pathvalidate 3.3.1](https://pypi.org/project/pathvalidate/3.3.1/) | `pathvalidate.sanitize_filename` | [pathvalidate-clean-posix-name](ports/developer-utilities/pathvalidate/) | MIT |
| 英文を指定幅で折り返す | [textwrap3 0.9.2](https://pypi.org/project/textwrap3/0.9.2/) | `textwrap3.wrap` | [textwrap3-wrap-words](ports/developer-utilities/textwrap3/) | PSF-2.0 |
| 表の列を左揃えで整列 | [texttable 1.7.4](https://pypi.org/project/texttable/1.7.4/) | `texttable.Texttable.draw` | [texttable-aligned-rows](ports/developer-utilities/texttable/) | MIT |
| 表をCSVに出力 | [prettytable 3.19.0](https://pypi.org/project/prettytable/3.19.0/) | `prettytable.PrettyTable.get_csv_string` | [prettytable-csv-export](ports/developer-utilities/prettytable/) | BSD-3-Clause |
| テストケース名を整形 | [parameterized 0.9.0](https://pypi.org/project/parameterized/0.9.0/) | `parameterized.parameterized.to_safe_name` | [parameterized-test-name](ports/developer-utilities/parameterized/) | BSD-2-Clause |
| 端末テキストに色を付ける | [colorama 0.4.6](https://pypi.org/project/colorama/0.4.6/) | `colorama.Fore / Back / Style` | [colorama-ansi-style](ports/developer-utilities/colorama/) | BSD-3-Clause |

### Web識別子と通信形式

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 国際化ドメイン名をASCIIに変換 | [idna 3.20](https://pypi.org/project/idna/3.20/) | `idna.encode` | [idna-ascii-domain](ports/web-standards/idna/) | BSD-3-Clause |
| WebSocketサーバーのフレームを生成 | [wsproto 1.3.2](https://pypi.org/project/wsproto/1.3.2/) | `wsproto.frame_protocol.FrameProtocol.send_data` | [wsproto-server-frame](ports/web-standards/wsproto/) | MIT |
| URLに子パスを追加 | [hyperlink 21.0.0](https://pypi.org/project/hyperlink/21.0.0/) | `hyperlink.URL.child / to_uri` | [hyperlink-child-path](ports/web-standards/hyperlink/) | MIT |
| 順序付きクエリを符号化 | [furl 2.1.4](https://pypi.org/project/furl/2.1.4/) | `furl.Query.encode` | [furl-query-string](ports/web-standards/furl/) | Unlicense |
| URIのパーセント表記を正規化 | [rfc3986 2.0.0](https://pypi.org/project/rfc3986/2.0.0/) | `rfc3986.normalizers.normalize_percent_characters` | [rfc3986-normalize-escapes](ports/web-standards/rfc3986/) | Apache-2.0 |
| RFC 6570のクエリテンプレートを展開 | [uritemplate 4.2.0](https://pypi.org/project/uritemplate/4.2.0/) | `uritemplate.expand` | [uritemplate-expand-query](ports/web-standards/uritemplate/) | BSD-3-Clause OR Apache-2.0 |
| 公開サフィックス規則を照合 | [publicsuffix2 2.20191221](https://pypi.org/project/publicsuffix2/2.20191221/) | `publicsuffix2.PublicSuffixList.get_tld` | [publicsuffix2-suffix-match](ports/web-standards/publicsuffix2/) | MIT |
| MIMEヘッダーのパラメーターを解析 | [python-multipart 0.0.34](https://pypi.org/project/python-multipart/0.0.34/) | `python_multipart.multipart.parse_options_header` | [python-multipart-header-options](ports/web-standards/python-multipart/) | Apache-2.0 |
| WebSocketのマスクを適用 | [websocket-client 1.9.2](https://pypi.org/project/websocket-client/1.9.2/) | `websocket.ABNF.mask` | [websocket-client-apply-mask](ports/web-standards/websocket-client/) | Apache-2.0 |
| Server-Sent Eventsを生成 | [sse-starlette 3.7.1](https://pypi.org/project/sse-starlette/3.7.1/) | `sse_starlette.ServerSentEvent.encode` | [sse-starlette-encode-event](ports/web-standards/sse-starlette/) | BSD-3-Clause |

### 短縮識別子とビット符号化

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| Luhn検査数字を計算 | [python-stdnum 2.2](https://pypi.org/project/python-stdnum/2.2/) | `stdnum.luhn.calc_check_digit` | [python-stdnum-luhn-digit](ports/identifiers-and-bytes/python-stdnum/) | LGPL-2.1-or-later |
| ISBN-10をISBN-13に変換 | [isbnlib 3.10.14](https://pypi.org/project/isbnlib/3.10.14/) | `isbnlib.to_isbn13` | [isbnlib-isbn13](ports/identifiers-and-bytes/isbnlib/) | LGPL-3.0-only |
| 128ビットULIDを符号化 | [python-ulid 4.2.0](https://pypi.org/project/python-ulid/4.2.0/) | `ulid.ULID.from_bytes` | [python-ulid-encode-bytes](ports/identifiers-and-bytes/python-ulid/) | MIT |
| 整数列をHashidsで符号化 | [hashids 1.3.1](https://pypi.org/project/hashids/1.3.1/) | `hashids.Hashids.encode` | [hashids-encode-integers](ports/identifiers-and-bytes/hashids/) | MIT |
| UUIDを短縮表記に変換 | [shortuuid 1.0.13](https://pypi.org/project/shortuuid/1.0.13/) | `shortuuid.encode` | [shortuuid-compact-uuid](ports/identifiers-and-bytes/shortuuid/) | BSD-3-Clause |
| 整数列をSqidsで符号化 | [sqids 0.5.2](https://pypi.org/project/sqids/0.5.2/) | `sqids.Sqids.encode` | [sqids-sequence-id](ports/identifiers-and-bytes/sqids/) | MIT |
| 画像シグネチャからMIMEタイプを判定 | [filetype 1.2.0](https://pypi.org/project/filetype/1.2.0/) | `filetype.types.image.Jpeg / Png / Gif` | [filetype-image-signature](ports/identifiers-and-bytes/filetype/) | MIT |
| バイト順マークを識別 | [charset-normalizer 3.5.3](https://pypi.org/project/charset-normalizer/3.5.3/) | `charset_normalizer.utils.identify_sig_or_bom` | [charset-normalizer-byte-order-mark](ports/identifiers-and-bytes/charset-normalizer/) | MIT |
| 整数を固定長ビット列に変換 | [bitarray 3.12.4](https://pypi.org/project/bitarray/3.12.4/) | `bitarray.util.int2ba` | [bitarray-integer-bits](ports/identifiers-and-bytes/bitarray/) | PSF-2.0 |
| 異なる幅の整数フィールドをビット単位で格納 | [bitstruct 8.24.0](https://pypi.org/project/bitstruct/8.24.0/) | `bitstruct.pack` | [bitstruct-pack-unsigned](ports/identifiers-and-bytes/bitstruct/) | MIT |

### HTML・CSS・文献テキスト

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| MarkdownのATX見出しをHTML化 | [markdown2 2.5.5](https://pypi.org/project/markdown2/2.5.5/) | `markdown2.markdown` | [markdown2-atx-render](ports/document-processing/markdown2/) | MIT |
| HTML段落をMarkdownに変換 | [html2text 2025.4.15](https://pypi.org/project/html2text/2025.4.15/) | `html2text.HTML2Text.handle` | [html2text-paragraph-markdown](ports/document-processing/html2text/) | GPL-3.0-or-later |
| HTML5要素をシリアライズ | [html5lib 1.1](https://pypi.org/project/html5lib/1.1/) | `html5lib.serializer.HTMLSerializer.render` | [html5lib-serialize-element](ports/document-processing/html5lib/) | MIT |
| CSS3の16進カラーを解析 | [tinycss2 1.5.1](https://pypi.org/project/tinycss2/1.5.1/) | `tinycss2.color3.parse_color` | [tinycss2-hex-color](ports/document-processing/tinycss2/) | BSD-3-Clause |
| CSSセレクタをXPathに変換 | [cssselect 1.6.0](https://pypi.org/project/cssselect/1.6.0/) | `cssselect.GenericTranslator.css_to_xpath` | [cssselect-selector-xpath](ports/document-processing/cssselect/) | BSD-3-Clause |
| CSS識別子をエスケープ | [soupsieve 4.1.3](https://pypi.org/project/soupsieve/4.1.3/) | `soupsieve.escape` | [soupsieve-escape-identifier](ports/document-processing/soupsieve/) | MIT |
| RSSの見出しとリンクを抽出 | [feedparser 6.0.14](https://pypi.org/project/feedparser/6.0.14/) | `feedparser.parse` | [feedparser-rss-items](ports/document-processing/feedparser/) | BSD-2-Clause |
| BibTeXの著者名を正規化 | [bibtexparser 1.4.4](https://pypi.org/project/bibtexparser/1.4.4/) | `bibtexparser.customization.getnames` | [bibtexparser-author-names](ports/document-processing/bibtexparser/) | BSD-3-Clause OR LGPL-3.0-or-later |
| 句読点を保持して単語を数える | [textstat 0.7.13](https://pypi.org/project/textstat/0.7.13/) | `textstat.lexicon_count` | [textstat-word-count](ports/document-processing/textstat/) | MIT |
| 英語の姓をSoundexに変換 | [jellyfish 1.3.0](https://pypi.org/project/jellyfish/1.3.0/) | `jellyfish.soundex` | [jellyfish-soundex-code](ports/document-processing/jellyfish/) | MIT |

### 標本統計と配列計算

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| フィボナッチ数を正確に計算 | [mpmath 1.4.1](https://pypi.org/project/mpmath/1.4.1/) | `mpmath.fib` | [mpmath-fibonacci](ports/statistical-computing/mpmath/) | BSD-3-Clause |
| Mann–Kendall検定のスコアとτを算出 | [pymannkendall 1.4.3](https://pypi.org/project/pymannkendall/1.4.3/) | `pymannkendall.original_test` | [pymannkendall-trend-score](ports/statistical-computing/pymannkendall/) | MIT |
| 独立2群のCohenのdを計算 | [pingouin 0.7.0](https://pypi.org/project/pingouin/0.7.0/) | `pingouin.compute_effsize` | [pingouin-cohen-d](ports/statistical-computing/pingouin/) | GPL-3.0-only |
| サンプルから最高密度区間を求める | [arviz 0.22.0](https://pypi.org/project/arviz/0.22.0/) | `arviz.hdi` | [arviz-credible-interval](ports/statistical-computing/arviz/) | Apache-2.0 |
| 重み付き分位点を計算 | [corner 2.3.0](https://pypi.org/project/corner/2.3.0/) | `corner.quantile` | [corner-sample-quantiles](ports/statistical-computing/corner/) | BSD-2-Clause |
| 標本の第1・第2 Lモーメントを計算 | [lmoments3 1.0.8](https://pypi.org/project/lmoments3/1.0.8/) | `lmoments3.lmom_ratios` | [lmoments3-sample-lmoments](ports/statistical-computing/lmoments3/) | GPL-3.0-or-later |
| 移動平均を計算 | [bottleneck 1.6.1](https://pypi.org/project/bottleneck/1.6.1/) | `bottleneck.move_mean` | [bottleneck-moving-mean](ports/statistical-computing/bottleneck/) | BSD-2-Clause |
| 不揃いの整数リストを平坦化 | [awkward 2.15.1](https://pypi.org/project/awkward/2.15.1/) | `awkward.flatten` | [awkward-flatten-lists](ports/statistical-computing/awkward/) | BSD-3-Clause |
| 疎行列の重複座標を集約 | [sparse 0.19.3](https://pypi.org/project/sparse/0.19.3/) | `sparse.COO` | [sparse-coalesce-coordinates](ports/statistical-computing/sparse/) | BSD-3-Clause |
| 距離共分散の二乗を算出 | [dcor 0.7](https://pypi.org/project/dcor/0.7/) | `dcor.distance_covariance_sqr` | [dcor-distance-covariance](ports/statistical-computing/dcor/) | MIT |

### 地図タイル・色・映像音声

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| WGS84座標をWebメルカトルに投影 | [pyproj 3.8.0](https://pypi.org/project/pyproj/3.8.0/) | `pyproj.Transformer.transform` | [pyproj-web-mercator](ports/geospatial-and-media/pyproj/) | MIT |
| 地図タイルURLを生成 | [xyzservices 2026.9.1](https://pypi.org/project/xyzservices/2026.9.1/) | `xyzservices.TileProvider.build_url` | [xyzservices-tile-url](ports/geospatial-and-media/xyzservices/) | BSD-3-Clause |
| 地図タイルの座標をquadkeyに変換 | [morecantile 7.1.0](https://pypi.org/project/morecantile/7.1.0/) | `morecantile.TileMatrixSet.quadkey` | [morecantile-quadkey](ports/geospatial-and-media/morecantile/) | MIT |
| H3セルの親セルを求める | [h3 4.5.1](https://pypi.org/project/h3/4.5.1/) | `h3.cell_to_parent` | [h3-cell-parent](ports/geospatial-and-media/h3/) | Apache-2.0 |
| 階層的なS2セルのトークンを生成 | [s2sphere 0.2.5](https://pypi.org/project/s2sphere/0.2.5/) | `s2sphere.CellId.from_face_pos_level / to_token` | [s2sphere-cell-token](ports/geospatial-and-media/s2sphere/) | MIT |
| CIELABからCIE XYZに変換 | [colorspacious 1.1.2](https://pypi.org/project/colorspacious/1.1.2/) | `colorspacious.cspace_convert` | [colorspacious-lab-xyz](ports/geospatial-and-media/colorspacious/) | MIT |
| RGBをHSLに変換 | [colour 0.1.5](https://pypi.org/project/colour/0.1.5/) | `colour.rgb2hsl` | [colour-rgb-hsl](ports/geospatial-and-media/colour/) | BSD-3-Clause |
| 音声のピークを正規化 | [pyloudnorm 0.2.0](https://pypi.org/project/pyloudnorm/0.2.0/) | `pyloudnorm.normalize.peak` | [pyloudnorm-peak-normalize](ports/geospatial-and-media/pyloudnorm/) | MIT |
| WebVTT字幕キューを読む | [webvtt-py 0.8.0](https://pypi.org/project/webvtt-py/0.8.0/) | `webvtt.from_string` | [webvtt-py-cue-text](ports/geospatial-and-media/webvtt-py/) | MIT |
| 測地座標を地球中心直交座標へ変換 | [pymap3d 3.2.0](https://pypi.org/project/pymap3d/3.2.0/) | `pymap3d.geodetic2ecef` | [pymap3d-ecef-position](ports/geospatial-and-media/pymap3d/) | BSD-2-Clause |

### Pythonソースと設定

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 文字オフセットを行・列に変換 | [asttokens 3.0.2](https://pypi.org/project/asttokens/3.0.2/) | `asttokens.LineNumbers.offset_to_line` | [asttokens-source-positions](ports/source-and-configuration/asttokens/) | Apache-2.0 |
| Pythonソースを物理行に分割 | [parso 0.8.7](https://pypi.org/project/parso/0.8.7/) | `parso.utils.split_lines` | [parso-source-lines](ports/source-and-configuration/parso/) | MIT |
| Pythonのトップレベル定義を抽出 | [jedi 0.20.1](https://pypi.org/project/jedi/0.20.1/) | `jedi.Script.get_names` | [jedi-module-names](ports/source-and-configuration/jedi/) | MIT |
| 制御フローグラフの複雑度を計算 | [mccabe 0.7.0](https://pypi.org/project/mccabe/0.7.0/) | `mccabe.PathGraph.complexity` | [mccabe-graph-complexity](ports/source-and-configuration/mccabe/) | MIT |
| 行頭インデント幅を測る | [pycodestyle 2.15.0](https://pypi.org/project/pycodestyle/2.15.0/) | `pycodestyle.expand_indent` | [pycodestyle-indent-widths](ports/source-and-configuration/pycodestyle/) | MIT |
| ドット区切りで辞書を検索 | [python-box 8.0.1](https://pypi.org/project/python-box/8.0.1/) | `box.Box.__getitem__` | [python-box-dotted-value](ports/source-and-configuration/python-box/) | MIT |
| 順序付きTOMLテーブルを書き出す | [toml 0.10.2](https://pypi.org/project/toml/0.10.2/) | `toml.dumps` | [toml-scalar-table](ports/source-and-configuration/toml/) | MIT |
| 設定値の変数参照を展開 | [configobj 5.0.9](https://pypi.org/project/configobj/5.0.9/) | `configobj.ConfigObj (template interpolation)` | [configobj-template-values](ports/source-and-configuration/configobj/) | BSD-3-Clause |
| フラットなXMLレコードを生成 | [dicttoxml 1.7.16](https://pypi.org/project/dicttoxml/1.7.16/) | `dicttoxml.dicttoxml` | [dicttoxml-record-xml](ports/source-and-configuration/dicttoxml/) | GPL-2.0-only |
| ローカルJSON参照を解決 | [jsonref 1.1.0](https://pypi.org/project/jsonref/1.1.0/) | `jsonref.replace_refs` | [jsonref-local-alias](ports/source-and-configuration/jsonref/) | MIT |

### Webアプリケーションの補助処理

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| HTTP日時を生成 | [waitress 3.0.2](https://pypi.org/project/waitress/3.0.2/) | `waitress.utilities.build_http_date` | [waitress-http-date](ports/web-application-utilities/waitress/) | ZPL-2.1 |
| GunicornのTCP待受アドレスを解析 | [gunicorn 27.0.1](https://pypi.org/project/gunicorn/27.0.1/) | `gunicorn.util.parse_address` | [gunicorn-bind-address](ports/web-application-utilities/gunicorn/) | MIT |
| ASGIのアクセスログ用ターゲットを生成 | [uvicorn 0.55.0](https://pypi.org/project/uvicorn/0.55.0/) | `uvicorn.protocols.utils.get_path_with_query_string` | [uvicorn-request-target](ports/web-application-utilities/uvicorn/) | BSD-3-Clause |
| 区切り文字付き整数列を解析 | [webargs 8.7.1](https://pypi.org/project/webargs/8.7.1/) | `webargs.fields.DelimitedList.deserialize` | [webargs-delimited-ints](ports/web-application-utilities/webargs/) | MIT |
| OpenAPIの操作定義を生成 | [apispec 6.10.1](https://pypi.org/project/apispec/6.10.1/) | `apispec.APISpec.path / to_dict` | [apispec-operation-document](ports/web-application-utilities/apispec/) | MIT |
| CORSの許可オリジンを照合 | [flask-cors 6.0.5](https://pypi.org/project/flask-cors/6.0.5/) | `flask_cors.core.get_cors_origins` | [flask-cors-origin-match](ports/web-application-utilities/flask-cors/) | MIT |
| HTML要素を生成 | [dominate 3.1.0](https://pypi.org/project/dominate/3.1.0/) | `dominate.tags` | [dominate-html-element](ports/web-application-utilities/dominate/) | LGPL-3.0-or-later |
| CSS色のチャンネルを取得 | [cssutils 2.15.0](https://pypi.org/project/cssutils/2.15.0/) | `cssutils.css.ColorValue` | [cssutils-color-channels](ports/web-application-utilities/cssutils/) | LGPL-3.0-or-later |
| CSSの長さ指定を圧縮 | [csscompressor 0.9.5](https://pypi.org/project/csscompressor/0.9.5/) | `csscompressor.compress` | [csscompressor-compact-lengths](ports/web-application-utilities/csscompressor/) | BSD-3-Clause |
| Engine.IOのバイナリメッセージを符号化 | [python-engineio 4.15.1](https://pypi.org/project/python-engineio/4.15.1/) | `engineio.packet.Packet.encode` | [python-engineio-binary-packet](ports/web-application-utilities/python-engineio/) | MIT |

### ファイルとデータ交換形式

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| グレースケールPNGを画素行に復号 | [pypng 0.20220715.0](https://pypi.org/project/pypng/0.20220715.0/) | `png.Reader.read` | [pypng-gray-pixels](ports/files-and-exchange/pypng/) | MIT |
| OLEのFILETIMEを日時に変換 | [olefile 0.47](https://pypi.org/project/olefile/0.47/) | `olefile.olefile.filetime2datetime` | [olefile-filetime](ports/files-and-exchange/olefile/) | BSD-2-Clause |
| DOSアーカイブ時刻を復号 | [rarfile 4.5](https://pypi.org/project/rarfile/4.5/) | `rarfile.parse_dos_time` | [rarfile-dos-timestamp](ports/files-and-exchange/rarfile/) | ISC |
| PDFの点を座標変換 | [pdfminer.six 20260107](https://pypi.org/project/pdfminer.six/20260107/) | `pdfminer.utils.apply_matrix_pt` | [pdfminer-six-page-transform](ports/files-and-exchange/pdfminer.six/) | MIT |
| PDFの境界ボックスの交差を求める | [pdfplumber 0.11.11](https://pypi.org/project/pdfplumber/0.11.11/) | `pdfplumber.utils.geometry.get_bbox_overlap` | [pdfplumber-box-overlap](ports/files-and-exchange/pdfplumber/) | MIT |
| PDFレイアウトの長さをポイントへ換算 | [fpdf2 2.9.0](https://pypi.org/project/fpdf2/2.9.0/) | `fpdf.util.get_scale_factor` | [fpdf2-points](ports/files-and-exchange/fpdf2/) | LGPL-3.0-only |
| 整数のOSCメッセージを符号化 | [python-osc 1.10.3](https://pypi.org/project/python-osc/1.10.3/) | `pythonosc.osc_message_builder.OscMessageBuilder` | [python-osc-int-message](ports/files-and-exchange/python-osc/) | Unlicense |
| HLSメディアセグメントを抽出 | [m3u8 6.0.0](https://pypi.org/project/m3u8/6.0.0/) | `m3u8.loads` | [m3u8-media-segments](ports/files-and-exchange/m3u8/) | MIT |
| SRT字幕ファイルを生成 | [srt 3.5.3](https://pypi.org/project/srt/3.5.3/) | `srt.compose` | [srt-subtitle-file](ports/files-and-exchange/srt/) | MIT |
| CAN FDの長さコードを計算 | [python-can 4.6.1](https://pypi.org/project/python-can/4.6.1/) | `can.util.len2dlc / dlc2len` | [python-can-fd-lengths](ports/files-and-exchange/python-can/) | LGPL-3.0-only |

### コレクションと識別子

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 半開区間の和集合を計算 | [portion 2.6.3](https://pypi.org/project/portion/2.6.3/) | `portion.closedopen / Interval.__or__` | [portion-interval-union](ports/collections-and-identifiers/portion/) | LGPL-3.0-or-later |
| ラベル付き半開区間を検索 | [intervaltree 3.2.1](https://pypi.org/project/intervaltree/3.2.1/) | `intervaltree.IntervalTree.overlap` | [intervaltree-overlap-query](ports/collections-and-identifiers/intervaltree/) | Apache-2.0 |
| 辞書の項目を値で並べる | [sortedcollections 2.1.0](https://pypi.org/project/sortedcollections/2.1.0/) | `sortedcollections.ValueSortedDict` | [sortedcollections-value-order](ports/collections-and-identifiers/sortedcollections/) | Apache-2.0 |
| 更新可能な優先度キューを取り出す | [heapdict 1.0.1](https://pypi.org/project/heapdict/1.0.1/) | `heapdict.heapdict.popitem` | [heapdict-priority-drain](ports/collections-and-identifiers/heapdict/) | BSD-3-Clause |
| MinHash署名の類似度を計算 | [datasketch 2.0.0](https://pypi.org/project/datasketch/2.0.0/) | `datasketch.MinHash.jaccard` | [datasketch-minhash-similarity](ports/collections-and-identifiers/datasketch/) | MIT |
| データ容量の単位を換算 | [bitmath 2.1.1](https://pypi.org/project/bitmath/2.1.1/) | `bitmath.Bitmath conversion methods` | [bitmath-unit-conversion](ports/collections-and-identifiers/bitmath/) | MIT |
| IPv4ネットワークを集約 | [netaddr 1.3.0](https://pypi.org/project/netaddr/1.3.0/) | `netaddr.cidr_merge` | [netaddr-merge-cidrs](ports/collections-and-identifiers/netaddr/) | BSD-3-Clause |
| 構造化した電話番号をE.164表記に変換 | [phonenumbers 9.0.44](https://pypi.org/project/phonenumbers/9.0.44/) | `phonenumbers.format_number` | [phonenumbers-e164](ports/collections-and-identifiers/phonenumbers/) | Apache-2.0 |
| ローマ数字を生成 | [roman 5.2](https://pypi.org/project/roman/5.2/) | `roman.toRoman` | [roman-numerals](ports/collections-and-identifiers/roman/) | ZPL-2.1 |
| バイト列をBase45に符号化 | [base45 0.4.4](https://pypi.org/project/base45/0.4.4/) | `base45.b45encode` | [base45-encode](ports/collections-and-identifiers/base45/) | BSD-2-Clause |

### 自然言語と文字処理

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| 単語頻度の尺度を変換 | [wordfreq 3.1.1](https://pypi.org/project/wordfreq/3.1.1/) | `wordfreq.zipf_to_freq / freq_to_zipf` | [wordfreq-zipf-frequency](ports/language-processing/wordfreq/) | Apache-2.0 |
| 連結した英単語を分割 | [wordninja 2.0.0](https://pypi.org/project/wordninja/2.0.0/) | `wordninja.LanguageModel.split` | [wordninja-segment-words](ports/language-processing/wordninja/) | MIT |
| 最長一致する接頭辞を検索 | [pygtrie 2.6.2](https://pypi.org/project/pygtrie/2.6.2/) | `pygtrie.CharTrie.longest_prefix` | [pygtrie-longest-prefix](ports/language-processing/pygtrie/) | Apache-2.0 |
| キーワードと一致位置を抽出 | [flashtext 2.7](https://pypi.org/project/flashtext/2.7/) | `flashtext.KeywordProcessor.extract_keywords` | [flashtext-keyword-spans](ports/language-processing/flashtext/) | MIT |
| ひらがなをカタカナに変換 | [jaconv 0.5.0](https://pypi.org/project/jaconv/0.5.0/) | `jaconv.hira2kata` | [jaconv-katakana](ports/language-processing/jaconv/) | MIT |
| 拼音の声調数字を声調記号に変換 | [pypinyin 0.55.0](https://pypi.org/project/pypinyin/0.55.0/) | `pypinyin.contrib.tone_convert.tone3_to_tone` | [pypinyin-tone-marks](ports/language-processing/pypinyin/) | MIT |
| LaTeXのギリシャ文字マクロをUnicodeに変換 | [pylatexenc 2.11](https://pypi.org/project/pylatexenc/2.11/) | `pylatexenc.latex2text.LatexNodes2Text` | [pylatexenc-greek-symbols](ports/language-processing/pylatexenc/) | MIT |
| 書記素クラスタに分割 | [uniseg 0.10.1](https://pypi.org/project/uniseg/0.10.1/) | `uniseg.graphemecluster.grapheme_clusters` | [uniseg-graphemes](ports/language-processing/uniseg/) | MIT |
| パターンからハイフネーション位置を求める | [pyphen 0.19.0](https://pypi.org/project/pyphen/0.19.0/) | `pyphen.Pyphen.positions` | [pyphen-pattern-hyphens](ports/language-processing/pyphen/) | GPL-2.0-or-later OR LGPL-2.1-or-later OR MPL-1.1 |
| UnicodeのカテゴリC文字を除去 | [sacremoses 0.2.0](https://pypi.org/project/sacremoses/0.2.0/) | `sacremoses.MosesPunctNormalizer.remove_control_chars` | [sacremoses-remove-controls](ports/language-processing/sacremoses/) | MIT |

### 金融・工学計算

| 用途 | 比較した原版 | Python API | Rustクレート | ライセンス |
| --- | --- | --- | --- | --- |
| キャッシュフローの正味現在価値を計算 | [numpy-financial 1.0.0](https://pypi.org/project/numpy-financial/1.0.0/) | `numpy_financial.npv` | [numpy-financial-net-present-value](ports/finance-and-engineering/numpy-financial/) | BSD-3-Clause |
| 金額を通貨の最小単位に変換 | [py-moneyed 3.0](https://pypi.org/project/py-moneyed/3.0/) | `moneyed.Money.get_amount_in_sub_unit` | [py-moneyed-minor-units](ports/finance-and-engineering/py-moneyed/) | BSD-3-Clause |
| 日付に営業日を加算 | [business-calendar 0.2.1](https://pypi.org/project/business-calendar/0.2.1/) | `business_calendar.Calendar.addbusdays` | [business-calendar-business-offset](ports/finance-and-engineering/business-calendar/) | MIT |
| 大円距離を計算 | [haversine 2.9.0](https://pypi.org/project/haversine/2.9.0/) | `haversine.haversine` | [haversine-great-circle](ports/finance-and-engineering/haversine/) | MIT |
| XYZ固定軸オイラー角をクォータニオンに変換 | [transforms3d 0.4.2](https://pypi.org/project/transforms3d/0.4.2/) | `transforms3d.euler.euler2quat` | [transforms3d-euler-quaternion](ports/finance-and-engineering/transforms3d/) | BSD-2-Clause |
| PID制御の応答を計算 | [simple-pid 2.0.1](https://pypi.org/project/simple-pid/2.0.1/) | `simple_pid.PID` | [simple-pid-controller-outputs](ports/finance-and-engineering/simple-pid/) | MIT |
| 有限状態機械の遷移を再生 | [transitions 0.9.3](https://pypi.org/project/transitions/0.9.3/) | `transitions.Machine` | [transitions-state-trace](ports/finance-and-engineering/transitions/) | MIT |
| 有向グラフをDOT形式に変換 | [pydot 4.0.1](https://pypi.org/project/pydot/4.0.1/) | `pydot.Dot.to_string` | [pydot-directed-graph](ports/finance-and-engineering/pydot/) | MIT |
| 全変数が異なる整数割り当てを列挙 | [python-constraint 1.4.0](https://pypi.org/project/python-constraint/1.4.0/) | `constraint.AllDifferentConstraint` | [python-constraint-distinct-assignments](ports/finance-and-engineering/python-constraint/) | BSD-2-Clause |
| 伝達関数の複素応答を評価 | [control 0.10.2](https://pypi.org/project/control/0.10.2/) | `control.evalfr` | [control-transfer-response](ports/finance-and-engineering/control/) | BSD-3-Clause |

### 試す

Rust stable と Cargo を用意し、使いたいサーバーをひとつ選びます。各サーバーは既定でループバックにバインドします。待受先は環境変数 `BIND_ADDR` で設定できます。

```sh
git clone https://github.com/hiraba/api-python2rust.git
cd api-python2rust
cargo run --locked -p datasette-rows
```

別のターミナルから、組み込みサンプルの本の一覧を取得できます。

```sh
curl 'http://127.0.0.1:8002/data/books.json?_shape=array'
```

```json
[{"id":1,"title":"Rust"},{"id":2,"title":"Python"}]
```

| 起動コマンド | 最初に試すリクエスト |
| --- | --- |
| `cargo run --locked -p todo-api` | `curl http://127.0.0.1:8000/todos` |
| `cargo run --locked -p httpbin-inspect` | `curl -A 'my-client/1.0' http://127.0.0.1:8001/user-agent` |
| `cargo run --locked -p datasette-rows` | `curl 'http://127.0.0.1:8002/data/books.json?_shape=arrayfirst'` |
| `cargo run --locked -p qrgen-api-rs` | `curl -o qr.png 'http://127.0.0.1:8003/qr?text=hello'` |
| `cargo run --locked -p mini-text-tools` | `curl 'http://127.0.0.1:8004/slug?text=Hello+World'` |
| `cargo run --locked -p beets-library` | `curl 'http://127.0.0.1:8005/stats'` |
| `cargo run --locked -p thumbor-fit` | `curl 'http://127.0.0.1:8006/unsafe/fit-in/120x80/demo.png' -o resized.png` |
| `cargo run --locked -p healthchecks-list` | `curl -H "X-Api-Key: $CHECKS_READ_KEY" 'http://127.0.0.1:8007/api/v1/checks/?tag=ops'` |
| `cargo run --locked -p wger-catalog` | `curl 'http://127.0.0.1:8008/api/v2/equipment/?limit=2'` |
| `cargo run --locked -p anitya-projects` | `curl 'http://127.0.0.1:8009/api/v2/projects/?items_per_page=2&page=1'` |

Healthchecksを試す場合は両方のターミナルで同じ32文字の `CHECKS_READ_KEY` を設定してください。各READMEに自分のデータの読み込み方を記載しています。

### パッケージ・ノートブック・予定・地図の起動例

上表の各Rust版のREADMEに起動コマンドとリクエスト例があります。[原版の固定リビジョンと比較用データ](docs/next-ports.md#日本語)から、Python版の公式テストも再現できます。

### 検証

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
```

Python 原版との HTTP 比較は Python 3.11 で実行できます。以下は macOS / Linux 用の手順です。互換テストはループバックの空きポートを使用します。

```sh
python3.11 -m venv .venv-todo
.venv-todo/bin/pip install -r ports/task-management/todo/tests/requirements.txt
.venv-todo/bin/python ports/task-management/todo/tests/compare.py

python3.11 -m venv .venv-ports
.venv-ports/bin/pip install -r tests/requirements.txt
.venv-ports/bin/python tests/compare_ports.py

python3.11 -m venv .venv-qr
.venv-qr/bin/pip install -r tests/requirements-qr.txt
.venv-qr/bin/python tests/compare_text_qr.py
```

beets・Thumbor・Healthchecks・wger・AnityaはLinuxまたはmacOSで、リポジトリのルートから以下を実行します。GitとPython 3.13が必要です。各原版を固定コミットで取得して一時環境にインストールし、実際の応答を比較します。

```sh
for port in beets thumbor healthchecks wger anitya; do
  sh tests/run_catalog_comparison.sh "$port" || exit 1
done
```

次の4件の比較には、pypiserver・Jupyter・RadicaleはPython 3.11、MapProxyはPython 3.12を使います。

```sh
for port in pypiserver jupyter radicale mapproxy; do
  sh tests/run_catalog_comparison.sh "$port" || exit 1
done
```

ライブラリ10件は次の手順で、固定した原版と比較できます（Python 3.12）。

```sh
python3.12 -m venv .venv-libraries
.venv-libraries/bin/pip install -r tests/requirements-libraries.txt
cargo build --workspace --locked
.venv-libraries/bin/python tests/compare_libraries.py
```

### 追加30件の比較テスト

Web・データ処理などの30件は、専用のPython 3.12環境で比較します。個別に実行するには `--port クレート名` を末尾に追加します。

```sh
python3.12 -m venv .venv-ecosystem
.venv-ecosystem/bin/pip install -r tests/requirements-ecosystem.txt
cargo build --workspace --locked
.venv-ecosystem/bin/python tests/compare_ecosystem.py
```

### ツールキットの比較テスト

メッセージング・文書・配列・構造化データの30件をPython 3.12の原版と比較します。個別に実行するには `--port クレート名` を指定します。

```sh
python3.12 -m venv .venv-toolkit
.venv-toolkit/bin/pip install -r tests/requirements-toolkit.txt
cargo build --workspace --locked
.venv-toolkit/bin/python tests/compare_toolkit.py
```

### 応用ライブラリの比較テスト

機械学習・可視化・インフラ・メディアなどの30件をPython 3.12の原版と比較します。個別に実行するには `--port クレート名` を指定します。

```sh
python3.12 -m venv .venv-applied
.venv-applied/bin/pip install -r tests/requirements-applied.txt
cargo build --workspace --locked
.venv-applied/bin/python tests/compare_applied.py
```

### 相互運用ライブラリの比較テスト

ノートブック・データ交換・暦・文書・コレクションなどの30件をPython 3.12の原版と比較します。個別に実行するには `--port クレート名` を指定します。

```sh
python3.12 -m venv .venv-interop
.venv-interop/bin/pip install -r tests/requirements-interop.txt
cargo build --workspace --locked
.venv-interop/bin/python tests/compare_interop.py
```

### 分野別ライブラリの比較テスト

開発ツール・文書処理・テキスト・科学計算などの30件をPython 3.12の原版と比較します。個別に実行するには `--port クレート名` を指定します。

```sh
python3.12 -m venv .venv-domain
.venv-domain/bin/pip install -r tests/requirements-domain.txt
cargo build --workspace --locked
.venv-domain/bin/python tests/compare_domain.py
```

### 用途別追加ライブラリの比較テスト

設定・レコード処理・プロトコル・暦・検索・シミュレーションなどの30件をPython 3.12の原版と比較します。個別に実行するには `--port クレート名` を指定します。

```sh
python3.12 -m venv .venv-specialist
.venv-specialist/bin/pip install -r tests/requirements-specialist.txt
cargo build --workspace --locked
.venv-specialist/bin/python tests/compare_specialist.py
```

### 計算・データ処理ライブラリの比較テスト

スケジュール・直列化・言語処理・地理座標・数値計算などの30件をPython 3.12の原版と比較します。検証環境にはKerasのNumPyバックエンドが使用するJAXも含まれます。個別に実行するには `--port クレート名` を指定します。

```sh
python3.12 -m venv .venv-computing
.venv-computing/bin/pip install -r tests/requirements-computing.txt
cargo build --workspace --locked
.venv-computing/bin/python tests/compare_computing.py
```

### 追加60ライブラリの比較テスト

開発ツール・通信・ファイル形式・言語処理・科学計算・メディア処理の60件をPython 3.12の原版と比較します。個別に実行するには `--port クレート名` を指定します。

```sh
python3.12 -m venv .venv-expansion
.venv-expansion/bin/pip install -r tests/requirements-expansion.txt
cargo build --workspace --locked
.venv-expansion/bin/python tests/compare_expansion.py
```

### 標準形式・科学計算ライブラリの比較テスト

CLI・Web標準・識別子・文書・統計・地理メディアの60件をPython 3.12の原版と比較します。個別に実行するには `--port クレート名` を指定します。

```sh
python3.12 -m venv .venv-standards
.venv-standards/bin/pip install -r tests/requirements-standards.txt
cargo build --workspace --locked
.venv-standards/bin/python tests/compare_standards.py
```

### 実務ライブラリの比較テスト

ソース・Web・ファイル・コレクション・自然言語・工学計算の60件をPython 3.12の原版と比較します。個別に実行するには `--port クレート名` を指定します。

```sh
python3.12 -m venv .venv-practical
.venv-practical/bin/pip install -r tests/requirements-practical.txt
cargo build --workspace --locked
.venv-practical/bin/python tests/compare_practical.py
```

### 移植を追加する

`ports/<用途>/<プロジェクト>/` の下にクレートと README を置き、ルートの Cargo workspace と上の一覧に登録してください。README には原版の固定リビジョン、対象エンドポイント、既知の差分、ライセンスを英語と日本語で記載し、同じ入力で原版と結果を比較できるテストを添えてください。

共通のテスト・文書には [BSD-3-Clause](LICENSE) を適用します。各移植は表に示したライセンスで配布し、原版のライセンス文を各ディレクトリに収録しています。

# Installed stable storage qualification

`storage-canister` contains the Wasm fixtures. `storage-tests` drives them
through Testkit and PocketIC. Run `make storage-setup` to prepare the local server
before running installed suites.

| Command | Coverage |
| --- | --- |
| `make storage-installed-test` | Upgrades, query isolation, rollback, deletion, and reuse |
| `make storage-engine-matrix` | Storage and `ic-stable-structures` Cell and B-tree correctness and costs |
| `make storage-read-paths` | Point, sorted multi-key, entry-range, and key-only reads |
| `make storage-lookahead` | Key-only advances on positioned entry iterators |
| `make storage-compare-release BENCHMARK_BASE=<tag>` | Matched engine matrix, read-path, and lifecycle measurements |

The release comparison uses the current Rust fixtures and the selected tag's
library and manifests. Choose a local tag that supports the fixture APIs and
target paths. It writes `paired.tsv` and six suite logs under
`target/evidence/release-comparison.*`. Server evidence is under
`target/evidence/testkit/`.

## Historical results

- [Cell and B-tree matrix](ENGINE-MATRIX.md)
- [Consumer benchmarks](CONSUMER-BENCHMARKS.md)
- [Deletion, read-path, and lookahead comparisons](https://github.com/dragginzgame/ic-storage/blob/1c22be850f1884c464e2c987929e2c1c81042afd/qualification/README.md)

Each report describes the versions and fixtures used at the time. Use the
commands above for measurements of the current checkout.

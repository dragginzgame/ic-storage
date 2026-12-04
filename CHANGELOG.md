# Changelog

## [0.80.11] - 2026-12-04

### 🛠️ Tooling

- Refresh the Toko Tooling snapshot to 0.47.7.
- Clarify supported upgrade and qualification workflows and label historical benchmark results.

## [0.80.10] - 2026-12-03

### 🛠️ Tooling

- Adopt Toko Tooling 0.47.5 and refresh the qualification lockfile.

## [0.80.9] - 2026-12-03

### 🛠️ Tooling

- Remove the retired package-name bans from the Wasm dependency check. [#17 Remove the anti-resurrection dependency bans for retired package names](https://github.com/dragginzgame/ic-storage/issues/17)

## [0.80.8] - 2026-12-02

### 🛠️ Tooling

- Adopt Toko Tooling 0.47.3.

### 🧪 Testing

- Share the read-path fixture through ordinary Rust modules and move B-tree reader tests into their own module. [#18 Give read-path probes ordinary modules and separate tree-reader tests](https://github.com/dragginzgame/ic-storage/issues/18)

## [0.80.7] - 2026-12-01

### 🛠️ Tooling

- Update ic-platform-runtime and adopt Toko Tooling 0.47.1.

### 🧪 Testing

- Run installed qualification with ic-testkit 0.111.0.
- Consolidate foreign header fixtures and verify that rejected layouts leave backing bytes intact. [#16 Consolidate historical directory and map header rejection fixtures](https://github.com/dragginzgame/ic-storage/issues/16)

## [0.80.6] - 2026-11-25

- Resolve each allocation ID once per lease read or write, including requests that cross extents.
- Simplify B-tree key search and value decoding. Cell and B-tree now share the same codec-length check.
- Against 0.80.5, 543 of 559 installed benchmark cases used fewer instructions and 16 matched. Measured peak heap and page growth matched across all cases.

## [0.80.5] - 2026-11-25

- Start inclusive forward and reverse ranges directly at an exact match in a B-tree branch.

## [0.80.4] - 2026-11-25

- B-tree search can compare a typed key with its stored encoding through `Storable::CMP_ENCODED`. Byte-vector and string keys skip pivot allocations. String comparisons validate the stored UTF-8. Existing codecs inherit decoded ordering and validation.

## [0.80.3] - 2026-11-25

- Add `next_key` and `next_back_key` on positioned entry iterators. These consume one key and skip its external value.
- On installed IC DB canisters, reading all 24 one-KiB rows across three pages used 5.4% fewer post-open instructions. All 204 pagination cases passed, including the direct upgrade from 0.80.2.

## [0.80.2] - 2026-11-25

- Make sorted multi-key visits available with default features. `try_visit_sorted_keys` returns the first visitor error before reading later keys.
- IC DB’s installed 32-hit projected read fell from 2,122,557 to 773,539 instructions with shared traversal. All 431 ordinary Storage engine cases matched 0.80.1.

## [0.80.1] - 2026-11-25

- Add `StableBTreeMap::keys_range(bounds)` for double-ended traversal without external value reads. The existing map layout reopens directly.
- Add experimental shared traversal for sorted multi-key reads under the `test-support` feature.

## [0.80.0] - 2026-11-25

### 💥 Breaking changes

- Require the new `ICPMAP001` B-tree format with per-map allocation settings. Loading a previous map refuses before writing. The V1 allocation directory also requires fresh backing. To retain data, export it with the previous release and import it into fresh V1 storage.
- Replace the collection backend with Storage-owned Cell and degree-six B-tree engines. Use fresh allocations for the new map and Cell formats. The set, vector, heap, log and region adapters are removed.
- Use Storage's own `Memory`, `Bound` and `Storable` types. Application codecs must implement the trait exported by Storage.

### Changes

- Adopt Toko Tooling 0.46.4 and its canonical Toko Studios Network Licence 1.1.
- Support three-component stable records, including Canic’s sharding registry rows.

## [0.79.0] - 2026-11-25

### 🚀 Features

- Batch exact-key deletion within loaded B-tree leaves. The published crate includes the optimized map engine. [#10 Support bounded bulk removal of sorted keys in the next Storage engine](https://github.com/dragginzgame/ic-storage/issues/10)

### 💥 Breaking changes

- The concrete iterator behind `adapter::MapIter` now belongs to the packaged engine. Callers that name the upstream iterator type should use `adapter::MapIter`. The retained map layout and public record codecs are compatible with 0.78.9.

## [0.78.9] - 2026-11-24

### 🚀 Features

- Add `StableBTreeMap::remove_many` for prepared sets of exact keys. It reports actual removals, including zero on retry. [#10 Support bounded bulk removal of sorted keys in the next Storage engine](https://github.com/dragginzgame/ic-storage/issues/10)

### 🎯 Qualification

- Measure point and batch instruction counts, Wasm growth and peak working heap for 126 and 1,022 physical deletions. Verify byte-identical rollback and successful retry.

### 🧪 Testing

- Adopt Toko Tooling 0.46.3 and select the CI setup script directly, retiring three unused action and cache files.

## [0.78.8] - 2026-11-20

- Adopt Toko Tooling 0.45.23 and respect the caller’s Cargo network mode in product and qualification checks (#9).

## [0.78.7] - 2026-11-19

- Adopt IC Platform 0.34.18, Platform Runtime 0.23.22 and Toko Tooling 0.45.21.
- Align workspace lints, storage type documentation and qualification endpoint budgets with the new rules.

## [0.78.6] - 2026-11-19

- Select the default physical backing at one boundary and verify independent volatile custody alongside IC stable memory.

- Adopt Toko Tooling 0.45.18 and group the qualification canister exports with their access policies and argument limits.

## [0.78.5] - 2026-11-19

- Adopt Toko Tooling 0.45.16 and share backing custody across host and Wasm builds.
- Compile the qualification canister without a module guard and run portable collection fixtures with explicit vector backing.

## [0.78.4] - 2026-11-19

- Adopt Toko Tooling 0.45.15 and its bounded CI diagnostic redaction.

### 🎯 Qualification

- Check the refusal reasons for namespace, allocation-limit and foreign-format failures alongside backing preservation.

## [0.78.3] - 2026-11-18

- Adopt Toko Tooling 0.45.8 and group host and Wasm backing implementations by target.

### 🎯 Qualification

- Check row and index counts and revision before exercising installed rollback.

## [0.78.2] - 2026-11-18

- Adopt Toko Tooling 0.45.6 in both workspaces.
- Run full release qualification during upload and keep the optional registry dry run lightweight.

## [0.78.1] - 2026-11-18

- Use the `ic-platform 0.34.16` stable-structures feature for collection engines and memory traits.
- Remove two unused Toko tooling helpers and their supporting policy files (#7).

## [0.78.0] - 2026-11-17

### ⚠️ Breaking changes

- The allocation directory now uses a Storage-owned binary layout and rejects
  0.77.0 backing. Start with fresh backing or export using the previous owner.
- Replace the Wire limits in `StorageConfig` with `directory_bytes`.

## [0.77.0] - 2026-11-17

### ⚠️ Breaking changes

- Replace the OP experiment with a single stable-memory `ic-storage` library.
- Restore merged named allocation governance from 0.64: 4,096 default allocations,
  128-byte canonical names, namespace grants and exclusive allocation leases.
- Use upstream ic-stable-structures 0.7.2 collection engines through checked leases.
- Remove active M0/derive/retained-heap packages and their qualification machinery.
- Use new directory identities; earlier OP and owned-collection storage requires
  explicit migration or fresh backing. No implicit reset or compatibility reader.

Earlier release notes remain in Git history and the local pre-replacement archive.

### ✅ Testing

- Qualify host collection reopen, allocation limits and ownership contracts.
- Qualify installed normal upgrades, failed-upgrade rollback, query discard,
  deletion and trapped multi-collection writes with Testkit 0.110.0.

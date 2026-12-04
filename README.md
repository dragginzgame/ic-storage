# IC Storage

One crate for named stable-memory allocations with an owned B-tree and Cell on the Internet Computer.

- Use names such as `app.users.v1` instead of assigning numeric memory IDs.
- Default limits: **4,096 named allocations**, **128 bytes per name**.
- Namespace grants and exclusive leases keep independently owned stores apart.
- The B-tree and Cell use Storage-owned memory and record interfaces.
- Ordinary stable-memory persistence on stable Rust 1.100.0.

See the [crate API and example](crates/ic-storage/README.md),
[design and format compatibility](docs/DESIGN.md), and
[allocation contract](docs/ALLOCATION.md).

## Development

Explicit setup: `make install-tools`, then `cargo fetch --locked` and
`cargo fetch --manifest-path qualification/Cargo.toml --locked`.
Common tools live under `.tools/host/bin` and `.tools/rust/common/bin`;
`make tools-check` checks their prepared identities offline.

| Command | Scope |
| --- | --- |
| `make test` | Allocation and owned collection integration, ownership compile failures and documentation examples |
| `make lint` | Product host targets and Wasm library |
| `make fmt-check` | Product and qualification formatting |
| `make storage-setup` | Explicit installed-test server preparation |
| `make storage-installed-test` | Actual IC upgrade, query isolation and trapped-write rollback |
| `make ci` | Formatting, dependency checks, host tests, docs, and product and qualification lint |

GitHub CI runs `make ci` and the installed test separately. Cargo checks use
the lockfile and inherit the caller’s network settings. See the
[qualification guide](qualification/README.md) for benchmark targets.

## Publication

For an authorized deployment, push the prepared version to GitHub first. From
the same clean release commit, run `make publish` to run the full release gate,
including the installed upgrade and rollback tests, and publish `ic-storage`
to crates.io. Prepare the local server with `make storage-setup` if needed.

`make publish-check` runs product host and Wasm lint and Cargo's publication
dry run. Both publication targets record evidence under `target/publication/`.

# Repository instructions

Read [the Storage design](docs/DESIGN.md) before implementation. The product
lives under `crates/ic-storage/`. Installed tests use the independent
[`qualification/` workspace](qualification/README.md).

Preserve the default limit of 4,096 allocations, the 128-byte canonical key
limit, namespace grants, exclusive backing custody, non-cloneable leases, and
refusal of unknown or corrupt data. Applications own schemas and explicitly
authorize migrations.
Do not modify the legacy sibling repository or reset consumer storage.

Follow [Toko Tooling](TOKO-TOOLING.md) and its revision-bound references. Use the
canonical exporter to update `vendor/toko-tooling/` and the
[snapshot receipt](.toko-tooling.snapshot).

Use Storage-owned `Memory` and `Storable` contracts and route stable-memory
system calls through `ic-platform-runtime`. Keep `ic-stable-structures` out of
product and normal canister graphs. The qualification matrix may use it as a
dev-dependency.

Keep the compiler pin and support floor at Rust 1.100.0. Check for active
Cargo, rustc and rustdoc processes before editing or compiling. Use focused,
locked checks and inherit the caller's Cargo network mode. Run setup explicitly.
Use `foo/mod.rs` for modules with children. Preserve source notices and
historical evidence.

Publish only `ic-storage` when explicitly requested.
Do not commit, push, publish or deploy without the corresponding user request.

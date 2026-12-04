# Named stable storage

The `ic-storage` crate owns named stable-memory allocations, a degree-six
B-tree, and a Cell. Hosts declare canonical `StableKey` names under namespace
grants and open exclusive, non-cloneable `RuntimeMemory` leases. See the
[allocation contract](ALLOCATION.md) for admission, custody, and directory layout.

## Collection layout

The B-tree uses bottom-up splits, underflow repair, and separate records for
large values. Its `ICPMAP001` header records codec bounds, allocation options,
the root pointer, entry count, and free lists. Bulk deletion stages up to
32 requested keys per batch and publishes the root after node writes.

The default node reservation target is 1 KiB. When both codecs are bounded,
the reservation uses three quarters of the maximum encoded node size, capped
at the configured target. The allocator rounds up to a block class and grows
to fit the actual frame. Block classes double from the configured allocation
unit, which defaults to 256 bytes. The target and unit are set when the map is
created and recovered on reopen. The Cell uses the `STORCELL` version 1
envelope and caches its decoded value under the lease. Applications implement
Storage's `Storable` and own their schemas.

## Upgrades and compatibility

After a heap-replacing upgrade, reconstruct the runtime, bootstrap declarations
and grants, then load the existing collections. Records stay in stable memory
across upgrades. Applications do not need a whole-heap save/load pass.

The V1 directory uses `ICPROOT1` and `ICPDIR01`. It refuses foreign or corrupt
directories before writing. Collection loaders also refuse incompatible
framing. To retain data from an unsupported format, export it with the previous
reader and import into fresh backing through an application-owned migration.
Collection creation requires a zero-page lease. Reset explicitly replaces a
collection and requires a host decision.

Native writes are not transactional. IC traps roll back the complete message,
including collection writes and directory growth. The
[installed tests](../qualification/README.md) exercise IC upgrades and rollback.

[Source provenance and original grants](../crates/ic-storage/SOURCES.md) ship
with the crate.

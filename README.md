# master_boot_record

[![check](https://github.com/partsfoundry/master_boot_record/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/partsfoundry/master_boot_record/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/partsfoundry/master_boot_record/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/partsfoundry/master_boot_record/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/partsfoundry/master_boot_record#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.88%2B-blue.svg)](https://github.com/partsfoundry/master_boot_record/blob/main/Cargo.toml)

The master boot record (MBR) is sector 0 of a disk, four primary partition entries and a two-byte
signature. This crate parses the MBR, names the logical blocks before the first partition that
belong to no partition, and writes and checks the protective MBR a `GPT` disk carries. It is
`no_std`, allocates nothing, has no `unsafe` and has no dependency.

The crate is not published on crates.io. Depend on it with a git dependency in `Cargo.toml`:

```toml
master_boot_record = { git = "https://github.com/partsfoundry/master_boot_record" }
```

Read the API documentation with `cargo doc --no-deps` in a checkout of this repository, or with
`cargo doc` in a crate that depends on it.

## The contract

- `MasterBootRecord::parse(sector)` reads the 512-byte record at sector 0 and returns the table, or
  `SignatureError` without the `0x55 0xaa` signature; `found()` gives the two bytes it read. Each
  entry is its type byte and two little-endian words, read from that entry's own offsets, and
  `entries()` returns all four.
- `PartitionEntry::is_used` and `contains`: an entry counts as used when its type and length are
  both non-zero, and it contains a logical block only inside its own extent, computed in 64 bits.
- `PartitionEntry::first_logical_block_address()` and `PartitionEntry::logical_block_count()` give
  the partition's extent in the disk's logical blocks, which the Unified Extensible Firmware Interface
  (UEFI) numbers by logical block address, not 512-byte sectors. The 512-byte record at offset 0
  is the MBR sector; a disk of another block size keeps the record at offset 0 and counts entry
  words in its own logical blocks.
- `MasterBootRecord::scratch_logical_block_range(maximum_logical_blocks)`: up to that many logical
  blocks ending just before the first used partition and starting no lower than block 1, as a
  `ScratchRange`. It returns a `ScratchRangeError` that names the refusal: a request for zero
  blocks, a protective MBR (a `GPT` disk keeps its header in that gap), a table with no used
  partition, or a first partition at block 0 or 1. A caller that gets an error must refuse to
  write. The blocks belong to no partition, and that does not make them empty: a bootloader,
  firmware or other program may use them, so the caller must know that nothing else lives in the
  gap before writing.
- `protective::write(sector, block_count)` writes a protective MBR: one record of type `0xEE`
  starting at logical block 1 and covering the disk, its size saturated to `0xFFFFFFFF` when 32 bits
  cannot hold it. It clears all 512 bytes of `sector` first, erasing the boot code, partition table
  and disk signature a caller may have read from the disk. `protective::validate(sector,
  block_count)` accepts exactly such a record, either size, and refuses a hybrid MBR (a second
  record with a type and a size) with `protective::ValidateError::DuplicateRecord`. Both take the
  first 512 bytes of the disk's first block, whatever its block size.

## EXAMPLES

```rust
use master_boot_record::MasterBootRecord;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut sector = [0u8; 512];
    sector[446 + 4] = 0x0b; // a FAT32 partition
    sector[446 + 8..446 + 12].copy_from_slice(&2048u32.to_le_bytes());
    sector[446 + 12..446 + 16].copy_from_slice(&61_000_000u32.to_le_bytes());
    sector[510] = 0x55;
    sector[511] = 0xaa;
    let table = MasterBootRecord::parse(&sector)?;
    // Eight logical blocks ending just before the partition.
    let range = table.scratch_logical_block_range(8)?;
    assert_eq!(range.first_logical_block_address(), 2040);
    assert_eq!(range.logical_block_count(), 8);
    Ok(())
}
```

## What is proven

Three Kani harnesses in `src/verification.rs` prove the properties below, and each has one
falsification patch under `falsifications/` that turns it red at its own assertion:

- `the_scratch_range_never_touches_a_partition_or_sector_zero`: no partition table makes the
  scratch range touch a used partition or logical block 0.
- `the_master_boot_record_parse_is_total_and_reads_each_entry_from_its_own_bytes`: the parse
  accepts exactly the sectors that end in the signature and reads each entry from its own bytes.
- `the_protective_master_boot_record_check_is_total`: the protective check never panics and
  accepts only a sector with the signature, a protective record starting at logical block 1 and
  covering the disk, and no second partition.

## Building and testing

Install Rust with [rustup](https://rustup.rs) and a C linker first. On Ubuntu,
`sudo apt install build-essential` installs the linker.

```sh
cargo build
cargo test
rustup target add aarch64-unknown-none-softfloat riscv64imac-unknown-none-elf x86_64-unknown-none
cargo build --lib --target aarch64-unknown-none-softfloat
cargo build --lib --target riscv64imac-unknown-none-elf
cargo build --lib --target x86_64-unknown-none
```

The crate has no feature flags, and `cargo test` runs the host tests and the doctests. The `fuzz/`
directory holds a cargo-fuzz target that feeds arbitrary bytes to `MasterBootRecord::parse` and
checks the table's scratch range. Install `cargo-fuzz`, a nightly toolchain and a C++ compiler
(`sudo apt install build-essential` on Ubuntu), then run it from the repository root. The run has no
end of its own, so limit it with `-max_total_time`:

```sh
cargo install --locked cargo-fuzz
rustup toolchain install nightly
cargo +nightly fuzz run master_boot_record_parse -- -max_total_time=600
```

### Running the proofs

Install [Kani](https://github.com/model-checking/kani) with `cargo install --locked
kani-verifier --version 0.68.0`, then run `cargo kani setup`. The setup step downloads a model
checker and installs a nightly Rust toolchain through rustup, so it needs network access. A full
`cargo kani` run takes about 30 seconds and peaks at about 0.4 gigabytes of memory. On Ubuntu,
install `time` with `sudo apt install time` before measuring it with `/usr/bin/time -v cargo kani`.
Run one harness with its full path:

```sh
cargo kani --harness verification::the_scratch_range_never_touches_a_partition_or_sector_zero --exact
```

A full `cargo kani` run prints warnings about an unstable feature, unsupported constructs,
`assume(false)` paths and unreachable code. Read its final line
instead: `Complete - 3 successfully verified harnesses, 0 failures, 3 total.` A single-harness run
ends with `Complete - 1 successfully verified harnesses, 0 failures, 1 total.`

### Running one falsification patch

Each patch under `falsifications/` weakens one property and turns its harness red. Apply one in a
clean checkout of `main`, where the proofs workflow checks that every patch applies, and run its
harness alone:

```sh
git apply falsifications/verification.the_scratch_range_never_touches_a_partition_or_sector_zero.patch
cargo kani --harness verification::the_scratch_range_never_touches_a_partition_or_sector_zero --exact
patch -R -p1 --no-backup-if-mismatch < falsifications/verification.the_scratch_range_never_touches_a_partition_or_sector_zero.patch
```

Kani prints `VERIFICATION:- FAILED` and names the failing assertion. Revert the patch before
applying another patch. The shared check workflows live in
[partsfoundry/crate-workflows](https://github.com/partsfoundry/crate-workflows). The script
`falsify.py` in its `helpers` folder checks the patches' form and replays them, and needs Python 3.

## BUGS

- Only the four primary entries are read: the crate does not follow an extended partition's chain
  of logical partitions, and it ignores the cylinder-head-sector fields.
- The scratch range names logical blocks that belong to no partition, not blocks known to be
  free: a caller must know that no bootloader or firmware occupies the gap before writing.
- `protective::validate` accepts the saturated size `0xFFFFFFFF` on any disk, not only on a disk
  too large for 32 bits.
- The crate owns no I/O: a caller reads sector 0 and writes the scratch range.

## Minimum Rust version

Rust 1.88. Check it with:

```sh
rustup toolchain install 1.88 --profile minimal
rustup target add --toolchain 1.88 aarch64-unknown-none-softfloat riscv64imac-unknown-none-elf x86_64-unknown-none
cargo +1.88 test
cargo +1.88 build --lib --target aarch64-unknown-none-softfloat
cargo +1.88 build --lib --target riscv64imac-unknown-none-elf
cargo +1.88 build --lib --target x86_64-unknown-none
```

## License

Licensed under either of the MIT license (`LICENSE-MIT`) or the Apache License, Version 2.0
(`LICENSE-APACHE`), at your option.

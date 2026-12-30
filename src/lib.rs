//! **The master boot record, and the gap before its first partition.** The gap belongs to no
//! partition, but a bootloader or firmware may use it, so a caller must know that nothing else
//! lives there before writing. The master boot record (`master_boot_record`, the standard term for
//! sector 0 of a disk) is sector 0 of a disk, with four primary partition entries and a two-byte
//! signature. This crate parses it and, from it, names the logical blocks that belong to no
//! partition. The crate was written for a caller that writes to a `VisionFive` 2 boot card: the
//! board boots from its microSD card, one `FAT32` partition in an MBR, while U-Boot boots from the
//! board's `QSPI` flash and does not read the gap, so the only blocks the caller names for a write
//! are before the first partition and after block 0: the alignment gap no filesystem owns. A sector
//! with no MBR signature gives a [`SignatureError`]; a protective MBR (`GPT`, whose header and table
//! live in that gap), no partitions, or a first partition at block 0 or 1 gives a
//! [`ScratchRangeError`] and no scratch range, and a caller must refuse to write on an error. A Kani
//! harness (`verification`) proves the range never touches a partition or block 0, for every table.
//!
//! The partition entry's start and length words count the disk's logical blocks, which the Unified
//! Extensible Firmware Interface (UEFI) numbers by logical block address, not 512-byte sectors;
//! the 512-byte record at offset 0 is the MBR sector.
//!
//! The [`protective`] module writes and checks the protective MBR a `GPT` disk carries: one record
//! of type `0xEE` that covers the disk.
//!
//! Pure computation: no I/O, no allocation, no `unsafe`, no dependency.
//!
//! # Example
//!
//! ```
//! use master_boot_record::MasterBootRecord;
//!
//! let mut sector = [0u8; 512];
//! sector[446 + 4] = 0x0b; // a FAT32 partition
//! sector[446 + 8..446 + 12].copy_from_slice(&2048u32.to_le_bytes());
//! sector[446 + 12..446 + 16].copy_from_slice(&61_000_000u32.to_le_bytes());
//! sector[510] = 0x55;
//! sector[511] = 0xaa;
//! let table = MasterBootRecord::parse(&sector)?;
//! let range = table.scratch_logical_block_range(8)?;
//! assert_eq!(range.first_logical_block_address(), 2040);
//! assert_eq!(range.logical_block_count(), 8);
//! # Ok::<(), Box<dyn core::error::Error>>(())
//! ```

#![no_std]
#![forbid(unsafe_code)]

/// The MBR's last two bytes on a valid table.
pub(crate) const MASTER_BOOT_RECORD_SIGNATURE: [u8; 2] = [0x55, 0xaa];

pub mod protective;
mod record;

pub use record::{
    MasterBootRecord, PartitionEntry, ScratchRange, ScratchRangeError, SignatureError,
};

#[cfg(kani)]
mod verification;

// Compile the README's EXAMPLES block as a doctest without adding it to the API docs.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
const _: () = ();

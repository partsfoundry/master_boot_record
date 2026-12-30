//! **The protective MBR**: the one record a `GPT` disk carries at sector 0, of type `0xEE` and
//! covering the whole disk, so a tool that predates `GPT` sees a disk entirely spoken for and does
//! not offer to initialize it.
//!
//! Only the two fields that do the protecting are checked: the record starts at logical block 1 and
//! covers the disk. The cylinder-head-sector fields are vestigial: `sgdisk` writes the real
//! cylinder, head and sector of the last block, macOS writes `FE FF FF`, and both are correct
//! because nothing reads them.
//!
//! The functions take the first 512 bytes of the disk's first block. A disk whose blocks are larger
//! keeps the record at the same offsets, and the rest of that block is the caller's.
//!
//! # Example
//!
//! ```
//! use master_boot_record::protective;
//!
//! let mut sector = [0u8; 512];
//! protective::write(&mut sector, 1 << 20);
//! protective::validate(&sector, 1 << 20)?;
//! # Ok::<(), Box<dyn core::error::Error>>(())
//! ```

/// The operating system type byte that makes a record protective. Not a filesystem, a keep-out
/// sign. The Unified Extensible Firmware Interface (UEFI) calls the field `OSType` in its legacy MBR
/// partition record, and `0xEE` is the value it reserves for a protective MBR.
///
/// # Examples
///
/// ```
/// use master_boot_record::protective::{self, PROTECTIVE_OPERATING_SYSTEM_TYPE};
///
/// let mut sector = [0u8; 512];
/// protective::write(&mut sector, 1 << 20);
/// assert_eq!(sector[446 + 4], PROTECTIVE_OPERATING_SYSTEM_TYPE);
/// ```
#[doc(alias = "OSType")]
pub const PROTECTIVE_OPERATING_SYSTEM_TYPE: u8 = 0xEE;

/// Where the four 16-byte partition records start.
const RECORDS: usize = 446;

/// Where the `0x55AA` signature sits, in every MBR since 1983.
const SIGNATURE: usize = 510;

/// Field offsets inside one 16-byte record. `OPERATING_SYSTEM_TYPE` is UEFI's `OSType` field.
#[doc(alias = "OSType")]
const OPERATING_SYSTEM_TYPE: usize = 4;
#[doc(alias = "StartingLBA")]
const START_LOGICAL_BLOCK_ADDRESS: usize = 8;
#[doc(alias = "SizeInLBA")]
const SIZE_BLOCKS: usize = 12;

/// What is wrong with a protective MBR.
///
/// Name: ratified 2026-12-26 (UTC). Refused `Problem` (an error type's name ends in `Error`). The
/// ruling is [partsfoundry/master_boot_record#24](https://github.com/partsfoundry/master_boot_record/issues/24#issuecomment-8081082186).
///
/// # Examples
///
/// ```
/// use master_boot_record::protective::{self, ValidateError};
///
/// let mut sector = [0u8; 512];
/// protective::write(&mut sector, 100);
/// assert_eq!(protective::validate(&sector, 100), Ok(()));
/// sector[446 + 4] = 0x0b; // a FAT32 partition, not the protective type
/// assert_eq!(
///     protective::validate(&sector, 100),
///     Err(ValidateError::NoProtectiveRecord)
/// );
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum ValidateError {
    /// The `0x55AA` at offset 510 is missing. Not an MBR at all.
    #[non_exhaustive]
    Signature {
        /// The two bytes at offset 510.
        found: [u8; 2],
    },
    /// No partition record of type `0xEE`. A disk with a real MBR partition table and no `GPT`.
    NoProtectiveRecord,
    /// A second non-empty record beside the protective one: a **hybrid MBR**, where the same disk
    /// is described twice and the two descriptions can disagree. Refused deliberately; see
    /// [`validate`]. The two records need not be equal.
    #[non_exhaustive]
    DuplicateRecord {
        /// The zero-based index of the second record among the four.
        index: usize,
    },
    /// The protective record does not start at logical block 1, so it does not cover the `GPT` it
    /// protects.
    #[doc(alias = "StartingLBA")]
    #[non_exhaustive]
    StartLogicalBlockAddress {
        /// The start that the record holds.
        found: u32,
    },
    /// The protective record's size, in logical blocks, does not cover the disk. Its whole job is
    /// to make a tool that does not know `GPT` see a full disk.
    #[doc(alias = "SizeInLBA")]
    #[non_exhaustive]
    SizeBlocks {
        /// The size that the record holds.
        found: u32,
    },
}

impl core::fmt::Display for ValidateError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ValidateError::Signature { found } => write!(
                f,
                "the 0x55AA signature is missing, found {:02X} {:02X}",
                found[0], found[1]
            ),
            ValidateError::NoProtectiveRecord => {
                f.write_str("no record has the protective type 0xEE")
            }
            ValidateError::DuplicateRecord { index } => {
                write!(f, "record {index} is a second partition: a hybrid MBR")
            }
            ValidateError::StartLogicalBlockAddress { found } => {
                write!(f, "the protective record starts at LBA {found}, not 1")
            }
            ValidateError::SizeBlocks { found } => {
                write!(
                    f,
                    "the protective record covers {found} blocks, not the disk"
                )
            }
        }
    }
}

impl core::error::Error for ValidateError {}

/// Write a protective MBR for a disk of `block_count` logical blocks into the first 512 bytes of its
/// first block.
///
/// It clears all 512 bytes of `sector` first, erasing any boot code, partition table and disk
/// signature they hold.
///
/// The size field is 32 bits, so on a disk larger than 2 TiB (at 512-byte blocks) it cannot hold
/// the truth and the convention is `0xFFFFFFFF`. That is the one place this format admits it is a
/// fiction.
///
/// ```
/// use master_boot_record::protective;
///
/// let mut sector = [0u8; 512];
/// protective::write(&mut sector, 1 << 20);
/// assert_eq!(protective::validate(&sector, 1 << 20), Ok(()));
/// ```
pub fn write(sector: &mut [u8; 512], block_count: u64) {
    sector.fill(0);
    let r = &mut sector[RECORDS..RECORDS + 16];
    r[OPERATING_SYSTEM_TYPE] = PROTECTIVE_OPERATING_SYSTEM_TYPE;
    // The cylinder-head-sector start field is 0x000200 ("cylinder 0, head 0, sector 2", which is
    // sector 1), and the end field is 0xFFFFFF, the standard "beyond cylinder-head-sector" marker.
    r[1..4].copy_from_slice(&[0x00, 0x02, 0x00]);
    r[5..8].copy_from_slice(&[0xFF, 0xFF, 0xFF]);
    r[START_LOGICAL_BLOCK_ADDRESS..START_LOGICAL_BLOCK_ADDRESS + 4]
        .copy_from_slice(&1u32.to_le_bytes());
    r[SIZE_BLOCKS..SIZE_BLOCKS + 4].copy_from_slice(&protective_size(block_count).to_le_bytes());
    sector[SIGNATURE] = 0x55;
    sector[SIGNATURE + 1] = 0xAA;
}

/// Check that the first 512 bytes of a disk's first block are a protective MBR for a disk of
/// `block_count` logical blocks.
///
/// A **hybrid MBR**, where records 2 to 4 also describe partitions so that a system that does not
/// know `GPT` can boot from them, is rejected ([`ValidateError::DuplicateRecord`]), except that a
/// record with a size of zero may be ignored by a reader (UEFI 2.10 section 5.2.1) and is not
/// counted. A hybrid MBR is a real thing people do (Boot Camp made a generation of them) and it is
/// also the format's worst failure mode: two descriptions of one disk, maintained by two different
/// tools, silently diverging. Refusing it is a decision rather than an omission, and the error
/// names it so the message can say so.
///
/// # Errors
///
/// The first that applies, in this order:
///
/// - [`ValidateError::Signature`]: the `0x55AA` signature is missing.
/// - [`ValidateError::NoProtectiveRecord`]: no record has type `0xEE`.
/// - [`ValidateError::DuplicateRecord`]: a second record has a type and a size.
/// - [`ValidateError::StartLogicalBlockAddress`]: the protective record does not start at block 1.
/// - [`ValidateError::SizeBlocks`]: its size does not cover the disk.
///
/// # Examples
///
/// ```
/// use master_boot_record::protective;
///
/// let mut sector = [0u8; 512];
/// protective::write(&mut sector, 1 << 20);
/// protective::validate(&sector, 1 << 20)?;
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
pub fn validate(sector: &[u8; 512], block_count: u64) -> Result<(), ValidateError> {
    if sector[SIGNATURE] != 0x55 || sector[SIGNATURE + 1] != 0xAA {
        return Err(ValidateError::Signature {
            found: [sector[SIGNATURE], sector[SIGNATURE + 1]],
        });
    }

    // Find the protective record first, then complain about anything beside it. Done in that
    // order because the two failures mean different things and the message has to be the right
    // one: a disk with a real MBR partition table and no 0xEE record is "not a GPT disk", while
    // a 0xEE record with company is a hybrid MBR.
    let operating_system_type = |i: usize| sector[RECORDS + i * 16 + OPERATING_SYSTEM_TYPE];
    let word = |at: usize| {
        u32::from_le_bytes([sector[at], sector[at + 1], sector[at + 2], sector[at + 3]])
    };
    let Some(i) = (0..4).find(|&i| operating_system_type(i) == PROTECTIVE_OPERATING_SYSTEM_TYPE)
    else {
        return Err(ValidateError::NoProtectiveRecord);
    };
    // A record whose size is zero may be ignored (UEFI 2.10 section 5.2.1), so a typed record with
    // no blocks is noise and not a second description of the disk.
    let size_of = |j: usize| word(RECORDS + j * 16 + SIZE_BLOCKS);
    if let Some(extra) =
        (0..4).find(|&j| j != i && operating_system_type(j) != 0x00 && size_of(j) != 0)
    {
        return Err(ValidateError::DuplicateRecord { index: extra });
    }

    let start = word(RECORDS + i * 16 + START_LOGICAL_BLOCK_ADDRESS);
    if start != 1 {
        return Err(ValidateError::StartLogicalBlockAddress { found: start });
    }
    let size = size_of(i);
    // Either the exact remainder of the disk or the saturated marker. Both are in the wild:
    // sgdisk and macOS both write the exact value on a small disk, and everybody writes
    // 0xFFFFFFFF once the disk is too big to describe.
    if size != protective_size(block_count) && size != u32::MAX {
        return Err(ValidateError::SizeBlocks { found: size });
    }
    Ok(())
}

/// Every logical block but the first, saturated to what 32 bits can hold.
fn protective_size(block_count: u64) -> u32 {
    u32::try_from(block_count.saturating_sub(1)).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_written_record_validates_and_parses_as_protective() {
        for blocks in [2, 1 << 20, u64::from(u32::MAX) + 1, u64::MAX] {
            let mut sector = [0xA5u8; 512];
            write(&mut sector, blocks);
            assert_eq!(validate(&sector, blocks), Ok(()));
            let parsed = crate::MasterBootRecord::parse(&sector).unwrap();
            assert_eq!(parsed.entries()[0].kind(), PROTECTIVE_OPERATING_SYSTEM_TYPE);
            assert_eq!(parsed.entries()[0].first_logical_block_address(), 1);
            assert_eq!(
                parsed.entries()[0].logical_block_count(),
                protective_size(blocks)
            );
            assert_eq!(
                parsed.scratch_logical_block_range(8),
                Err(crate::ScratchRangeError::ProtectiveRecord)
            );
        }
    }

    #[test]
    fn each_validate_error_is_named() {
        let mut good = [0u8; 512];
        write(&mut good, 100);

        let mut s = good;
        s[511] = 0;
        assert_eq!(
            validate(&s, 100),
            Err(ValidateError::Signature {
                found: [0x55, 0x00]
            })
        );

        let mut s = good;
        s[RECORDS + OPERATING_SYSTEM_TYPE] = 0x83;
        assert_eq!(validate(&s, 100), Err(ValidateError::NoProtectiveRecord));

        let mut s = good;
        s[RECORDS + 16 + OPERATING_SYSTEM_TYPE] = 0x0b;
        assert_eq!(
            validate(&s, 100),
            Ok(()),
            "a typed record with no size is ignored"
        );
        s[RECORDS + 16 + SIZE_BLOCKS] = 1;
        assert_eq!(
            validate(&s, 100),
            Err(ValidateError::DuplicateRecord { index: 1 })
        );

        let mut s = good;
        s[RECORDS + START_LOGICAL_BLOCK_ADDRESS] = 2;
        assert_eq!(
            validate(&s, 100),
            Err(ValidateError::StartLogicalBlockAddress { found: 2 })
        );

        assert_eq!(
            validate(&good, 101),
            Err(ValidateError::SizeBlocks { found: 99 })
        );
        let mut s = good;
        s[RECORDS + SIZE_BLOCKS..RECORDS + SIZE_BLOCKS + 4].copy_from_slice(&[0xFF; 4]);
        assert_eq!(
            validate(&s, 101),
            Ok(()),
            "the saturated size covers any disk"
        );
    }

    /// The protective record may sit in any of the four slots, and its start and size are read
    /// from that slot.
    #[test]
    fn a_protective_record_in_a_later_slot_is_read_from_that_slot() {
        let mut good = [0u8; 512];
        write(&mut good, 100);
        let mut s = [0u8; 512];
        s[RECORDS + 16..RECORDS + 32].copy_from_slice(&good[RECORDS..RECORDS + 16]);
        s[SIGNATURE..].copy_from_slice(&good[SIGNATURE..]);
        assert_eq!(validate(&s, 100), Ok(()));
        s[RECORDS + 16 + START_LOGICAL_BLOCK_ADDRESS] = 3;
        assert_eq!(
            validate(&s, 100),
            Err(ValidateError::StartLogicalBlockAddress { found: 3 })
        );
    }

    #[test]
    fn a_missing_signature_reports_the_two_bytes_it_found() {
        let mut s = [0u8; 512];
        write(&mut s, 100);
        s[510] = 0x12;
        s[511] = 0x34;
        assert_eq!(
            validate(&s, 100),
            Err(ValidateError::Signature {
                found: [0x12, 0x34]
            })
        );
    }

    #[test]
    fn validate_error_is_hash_and_equal_values_hash_alike() {
        extern crate std;
        use std::collections::hash_map::DefaultHasher;
        use std::hash::Hasher;
        fn assert_hash<T: core::hash::Hash>() {}
        fn hash<T: core::hash::Hash>(value: &T) -> u64 {
            let mut hasher = DefaultHasher::new();
            value.hash(&mut hasher);
            hasher.finish()
        }
        assert_hash::<ValidateError>();
        let error = ValidateError::Signature {
            found: [0x12, 0x34],
        };
        let same_error = error;
        assert_eq!(hash(&error), hash(&same_error));
    }

    #[test]
    fn each_validate_error_says_what_it_is() {
        extern crate std;
        use std::string::ToString;
        assert_eq!(
            ValidateError::Signature {
                found: [0x12, 0x34]
            }
            .to_string(),
            "the 0x55AA signature is missing, found 12 34"
        );
        assert_eq!(
            ValidateError::NoProtectiveRecord.to_string(),
            "no record has the protective type 0xEE"
        );
        assert_eq!(
            ValidateError::DuplicateRecord { index: 2 }.to_string(),
            "record 2 is a second partition: a hybrid MBR"
        );
        assert_eq!(
            ValidateError::StartLogicalBlockAddress { found: 5 }.to_string(),
            "the protective record starts at LBA 5, not 1"
        );
        assert_eq!(
            ValidateError::SizeBlocks { found: 7 }.to_string(),
            "the protective record covers 7 blocks, not the disk"
        );
    }
}

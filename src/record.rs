//! **The record itself**: the four primary partition entries parsed from sector 0, and the
//! logical blocks before the first partition that belong to none of them.

use crate::MASTER_BOOT_RECORD_SIGNATURE;
use crate::protective::PROTECTIVE_OPERATING_SYSTEM_TYPE;

/// One of the four primary partition entries.
///
/// # Examples
///
/// ```
/// use master_boot_record::MasterBootRecord;
///
/// let mut sector = [0u8; 512];
/// sector[446 + 4] = 0x0b; // a FAT32 partition
/// sector[446 + 8..446 + 12].copy_from_slice(&2048u32.to_le_bytes());
/// sector[446 + 12..446 + 16].copy_from_slice(&100u32.to_le_bytes());
/// sector[510] = 0x55;
/// sector[511] = 0xaa;
/// let table = MasterBootRecord::parse(&sector)?;
/// let entry = table.entries()[0];
/// assert_eq!(entry.kind(), 0x0b);
/// assert_eq!(entry.first_logical_block_address(), 2048);
/// assert_eq!(entry.logical_block_count(), 100);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PartitionEntry {
    /// The type byte; 0 is an unused entry.
    pub(crate) kind: u8,
    /// First logical block address of the partition.
    #[doc(alias = "StartingLBA")]
    pub(crate) first_logical_block_address: u32,
    /// Number of logical blocks in the partition.
    #[doc(alias = "SizeInLBA")]
    pub(crate) logical_block_count: u32,
}

impl PartitionEntry {
    /// The type byte; 0 is an unused entry.
    #[must_use]
    pub const fn kind(&self) -> u8 {
        self.kind
    }

    /// First logical block address of the partition.
    #[doc(alias = "StartingLBA")]
    #[must_use]
    pub const fn first_logical_block_address(&self) -> u32 {
        self.first_logical_block_address
    }

    /// Number of logical blocks in the partition.
    #[doc(alias = "SizeInLBA")]
    #[must_use]
    pub const fn logical_block_count(&self) -> u32 {
        self.logical_block_count
    }

    /// Is this entry a partition at all? Unused entries are type 0 or zero length.
    ///
    /// # Examples
    ///
    /// ```
    /// use master_boot_record::MasterBootRecord;
    ///
    /// let mut sector = [0u8; 512];
    /// sector[446 + 4] = 0x0b;
    /// sector[446 + 8..446 + 12].copy_from_slice(&2048u32.to_le_bytes());
    /// sector[446 + 12..446 + 16].copy_from_slice(&100u32.to_le_bytes());
    /// sector[510] = 0x55;
    /// sector[511] = 0xaa;
    /// let table = MasterBootRecord::parse(&sector)?;
    /// assert!(table.entries()[0].is_used());
    /// assert!(!table.entries()[1].is_used());
    /// # Ok::<(), Box<dyn core::error::Error>>(())
    /// ```
    #[must_use]
    pub const fn is_used(&self) -> bool {
        self.kind != 0 && self.logical_block_count != 0
    }

    /// Does this partition contain the logical block `block`? Computed in 64 bits, so an entry
    /// whose end passes 2^32 still contains what it claims to.
    ///
    /// # Examples
    ///
    /// ```
    /// use master_boot_record::MasterBootRecord;
    ///
    /// let mut sector = [0u8; 512];
    /// sector[446 + 4] = 0x0b;
    /// sector[446 + 8..446 + 12].copy_from_slice(&2048u32.to_le_bytes());
    /// sector[446 + 12..446 + 16].copy_from_slice(&100u32.to_le_bytes());
    /// sector[510] = 0x55;
    /// sector[511] = 0xaa;
    /// let table = MasterBootRecord::parse(&sector)?;
    /// let entry = table.entries()[0];
    /// assert!(entry.contains(2048));
    /// assert!(entry.contains(2147));
    /// assert!(!entry.contains(2047));
    /// assert!(!entry.contains(2148));
    /// # Ok::<(), Box<dyn core::error::Error>>(())
    /// ```
    #[must_use]
    pub const fn contains(&self, block: u64) -> bool {
        self.is_used()
            && block >= self.first_logical_block_address as u64
            && block < self.first_logical_block_address as u64 + self.logical_block_count as u64
    }
}

/// Logical blocks that belong to no partition: where they start and how many there are.
///
/// # Examples
///
/// ```
/// use master_boot_record::MasterBootRecord;
///
/// let mut sector = [0u8; 512];
/// sector[446 + 4] = 0x0b;
/// sector[446 + 8..446 + 12].copy_from_slice(&2048u32.to_le_bytes());
/// sector[446 + 12..446 + 16].copy_from_slice(&100u32.to_le_bytes());
/// sector[510] = 0x55;
/// sector[511] = 0xaa;
/// let range = MasterBootRecord::parse(&sector)?.scratch_logical_block_range(8)?;
/// assert_eq!(range.first_logical_block_address(), 2040);
/// assert_eq!(range.logical_block_count(), 8);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScratchRange {
    /// First logical block of the range.
    first_logical_block_address: u32,
    /// Number of logical blocks in the range.
    logical_block_count: u32,
}

impl ScratchRange {
    /// First logical block of the range.
    #[must_use]
    pub const fn first_logical_block_address(&self) -> u32 {
        self.first_logical_block_address
    }

    /// Number of logical blocks in the range.
    #[must_use]
    pub const fn logical_block_count(&self) -> u32 {
        self.logical_block_count
    }
}

/// Why a table gives no scratch range.
///
/// # Examples
///
/// ```
/// use master_boot_record::protective::PROTECTIVE_OPERATING_SYSTEM_TYPE;
/// use master_boot_record::{MasterBootRecord, ScratchRangeError};
///
/// let mut sector = [0u8; 512];
/// sector[446 + 4] = PROTECTIVE_OPERATING_SYSTEM_TYPE;
/// sector[446 + 8..446 + 12].copy_from_slice(&1u32.to_le_bytes());
/// sector[446 + 12..446 + 16].copy_from_slice(&u32::MAX.to_le_bytes());
/// sector[510] = 0x55;
/// sector[511] = 0xaa;
/// let table = MasterBootRecord::parse(&sector)?;
/// assert_eq!(
///     table.scratch_logical_block_range(8),
///     Err(ScratchRangeError::ProtectiveRecord)
/// );
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ScratchRangeError {
    /// A used record is protective.
    ProtectiveRecord,
    /// No record is used.
    NoPartitions,
    /// The first used partition starts at block 0 or 1.
    #[non_exhaustive]
    NoGapBeforeFirstPartition {
        /// Where the first used partition starts.
        first_logical_block_address: u32,
    },
    /// The request is for zero blocks.
    ZeroLogicalBlocks,
}

impl core::fmt::Display for ScratchRangeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ScratchRangeError::ProtectiveRecord => {
                f.write_str("the table has a used protective record")
            }
            ScratchRangeError::NoPartitions => f.write_str("the table has no used partition"),
            ScratchRangeError::NoGapBeforeFirstPartition {
                first_logical_block_address,
            } => write!(
                f,
                "the first used partition starts at logical block {first_logical_block_address}, so there is no gap"
            ),
            ScratchRangeError::ZeroLogicalBlocks => {
                f.write_str("the request asks for zero logical blocks")
            }
        }
    }
}

impl core::error::Error for ScratchRangeError {}

/// Sector 0 does not end in the MBR signature.
///
/// # Examples
///
/// ```
/// use master_boot_record::MasterBootRecord;
///
/// let sector = [0u8; 512];
/// match MasterBootRecord::parse(&sector) {
///     Ok(_) => unreachable!("a zero sector has no MBR signature"),
///     Err(error) => assert_eq!(error.found(), [0x00, 0x00]),
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct SignatureError {
    found: [u8; 2],
}

impl SignatureError {
    /// The two bytes at offset 510.
    #[must_use]
    pub const fn found(&self) -> [u8; 2] {
        self.found
    }
}

impl core::fmt::Display for SignatureError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("invalid MBR signature: expected 0x55 0xAA")
    }
}

impl core::error::Error for SignatureError {}

/// **A parsed master boot record (MBR)**: the four primary entries.
///
/// # Examples
///
/// ```
/// use master_boot_record::MasterBootRecord;
///
/// let mut sector = [0u8; 512];
/// sector[446 + 4] = 0x0b;
/// sector[446 + 8..446 + 12].copy_from_slice(&2048u32.to_le_bytes());
/// sector[446 + 12..446 + 16].copy_from_slice(&100u32.to_le_bytes());
/// sector[510] = 0x55;
/// sector[511] = 0xaa;
/// let table = MasterBootRecord::parse(&sector)?;
/// assert_eq!(table.entries()[0].kind(), 0x0b);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[doc(alias = "mbr")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MasterBootRecord {
    /// Entries 0 to 3, as on disk.
    pub(crate) entries: [PartitionEntry; 4],
}

impl MasterBootRecord {
    /// Entries 0 to 3, as on disk.
    #[must_use]
    pub const fn entries(&self) -> &[PartitionEntry; 4] {
        &self.entries
    }

    /// **Parse sector 0** into its four partition entries.
    ///
    /// # Errors
    ///
    /// [`SignatureError`] when bytes 510 and 511 are not `0x55 0xAA`.
    ///
    /// ```
    /// use master_boot_record::MasterBootRecord;
    ///
    /// let mut s = [0u8; 512];
    /// s[446 + 4] = 0x0b; // FAT32
    /// s[446 + 8..446 + 12].copy_from_slice(&2048u32.to_le_bytes());
    /// s[446 + 12..446 + 16].copy_from_slice(&61_000_000u32.to_le_bytes());
    /// s[510] = 0x55;
    /// s[511] = 0xaa;
    /// let mbr = MasterBootRecord::parse(&s)?;
    /// assert_eq!(mbr.entries()[0].first_logical_block_address(), 2048);
    /// // Eight logical blocks ending just before the partition.
    /// let range = mbr.scratch_logical_block_range(8)?;
    /// assert_eq!(range.first_logical_block_address(), 2040);
    /// assert_eq!(range.logical_block_count(), 8);
    /// # Ok::<(), Box<dyn core::error::Error>>(())
    /// ```
    pub fn parse(sector: &[u8; 512]) -> Result<MasterBootRecord, SignatureError> {
        if sector[510..512] != MASTER_BOOT_RECORD_SIGNATURE {
            return Err(SignatureError {
                found: [sector[510], sector[511]],
            });
        }
        let mut entries = [PartitionEntry::default(); 4];
        for (i, e) in entries.iter_mut().enumerate() {
            let at = 446 + 16 * i;
            let le = |o: usize| {
                u32::from_le_bytes([
                    sector[at + o],
                    sector[at + o + 1],
                    sector[at + o + 2],
                    sector[at + o + 3],
                ])
            };
            *e = PartitionEntry {
                kind: sector[at + 4],
                first_logical_block_address: le(8),
                logical_block_count: le(12),
            };
        }
        Ok(MasterBootRecord { entries })
    }

    /// The first used partition's first logical block, or `None` when nothing is partitioned.
    #[must_use]
    pub(crate) fn first_start(&self) -> Option<u32> {
        self.entries
            .iter()
            .filter(|e| e.is_used())
            .map(|e| e.first_logical_block_address)
            .min()
    }

    /// **Up to `maximum_logical_blocks` logical blocks that belong to no partition**, as a
    /// [`ScratchRange`] that ends before the first used partition and starts no lower than logical
    /// block 1.
    ///
    /// The blocks may still be in use: a bootloader, firmware or other program may keep data there,
    /// so the caller must know that nothing else lives in the gap before writing.
    ///
    /// # Errors
    ///
    /// The first that applies:
    ///
    /// - [`ScratchRangeError::ZeroLogicalBlocks`]: `maximum_logical_blocks` is 0.
    /// - [`ScratchRangeError::ProtectiveRecord`]: a used record is protective.
    /// - [`ScratchRangeError::NoPartitions`]: no record is used.
    /// - [`ScratchRangeError::NoGapBeforeFirstPartition`]: the first used partition starts at block 0
    ///   or 1.
    ///
    /// # Examples
    ///
    /// A caller may write to a `VisionFive` 2 boot card only before the first partition:
    ///
    /// ```
    /// use master_boot_record::MasterBootRecord;
    ///
    /// let mut sector = [0u8; 512];
    /// sector[446 + 4] = 0x0b;
    /// sector[446 + 8..446 + 12].copy_from_slice(&2048u32.to_le_bytes());
    /// sector[446 + 12..446 + 16].copy_from_slice(&(1u32 << 20).to_le_bytes());
    /// sector[510] = 0x55;
    /// sector[511] = 0xaa;
    /// let range = MasterBootRecord::parse(&sector)?.scratch_logical_block_range(8)?;
    /// assert_eq!(range.first_logical_block_address(), 2040);
    /// assert_eq!(range.logical_block_count(), 8);
    /// # Ok::<(), Box<dyn core::error::Error>>(())
    /// ```
    pub fn scratch_logical_block_range(
        &self,
        maximum_logical_blocks: u32,
    ) -> Result<ScratchRange, ScratchRangeError> {
        if maximum_logical_blocks == 0 {
            return Err(ScratchRangeError::ZeroLogicalBlocks);
        }
        if self
            .entries
            .iter()
            .any(|e| e.is_used() && e.kind == PROTECTIVE_OPERATING_SYSTEM_TYPE)
        {
            return Err(ScratchRangeError::ProtectiveRecord);
        }
        let Some(first) = self.first_start() else {
            return Err(ScratchRangeError::NoPartitions);
        };
        // The gap is [1, first); empty when first is 0 or 1.
        let gap = first.saturating_sub(1);
        if gap == 0 {
            return Err(ScratchRangeError::NoGapBeforeFirstPartition {
                first_logical_block_address: first,
            });
        }
        let count = if maximum_logical_blocks < gap {
            maximum_logical_blocks
        } else {
            gap
        };
        Ok(ScratchRange {
            first_logical_block_address: first - count,
            logical_block_count: count,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sector(entries: &[(u8, u32, u32)]) -> [u8; 512] {
        let mut s = [0u8; 512];
        for (i, &(kind, start, len)) in entries.iter().enumerate() {
            let at = 446 + 16 * i;
            s[at + 4] = kind;
            s[at + 8..at + 12].copy_from_slice(&start.to_le_bytes());
            s[at + 12..at + 16].copy_from_slice(&len.to_le_bytes());
        }
        s[510] = 0x55;
        s[511] = 0xaa;
        s
    }

    #[test]
    fn no_signature_no_table() {
        let mut s = sector(&[(0x0b, 2048, 100)]);
        s[511] = 0;
        assert!(MasterBootRecord::parse(&s).is_err());
    }

    #[test]
    fn a_bad_signature_reports_the_two_bytes_it_found() {
        let mut s = sector(&[(0x0b, 2048, 100)]);
        s[510] = 0x12;
        s[511] = 0x34;
        let e = MasterBootRecord::parse(&s).unwrap_err();
        assert_eq!(e.found(), [0x12, 0x34]);
        extern crate std;
        use std::string::ToString;
        assert_eq!(e.to_string(), "invalid MBR signature: expected 0x55 0xAA");
        fn assert_error<T: core::error::Error>() {}
        assert_error::<SignatureError>();
    }

    #[test]
    fn the_scratch_range_ends_before_the_lowest_partition_whatever_its_slot() {
        let master_boot_record =
            MasterBootRecord::parse(&sector(&[(0x83, 1_000_000, 10), (0x0b, 2048, 900_000)]))
                .unwrap();
        let range = master_boot_record.scratch_logical_block_range(8).unwrap();
        assert_eq!(range.first_logical_block_address(), 2040);
        assert_eq!(range.logical_block_count(), 8);
        // A gap smaller than the ask is used whole, and never reaches block 0.
        let master_boot_record = MasterBootRecord::parse(&sector(&[(0x0b, 4, 100)])).unwrap();
        let range = master_boot_record.scratch_logical_block_range(8).unwrap();
        assert_eq!(range.first_logical_block_address(), 1);
        assert_eq!(range.logical_block_count(), 3);
    }

    #[test]
    fn a_protective_master_boot_record_or_a_partition_at_block_one_has_no_scratch() {
        let protective =
            MasterBootRecord::parse(&sector(&[(PROTECTIVE_OPERATING_SYSTEM_TYPE, 1, u32::MAX)]))
                .unwrap();
        assert_eq!(
            protective.scratch_logical_block_range(1),
            Err(ScratchRangeError::ProtectiveRecord)
        );
        assert_eq!(
            protective.scratch_logical_block_range(0),
            Err(ScratchRangeError::ZeroLogicalBlocks)
        );
        let tight = MasterBootRecord::parse(&sector(&[(0x0b, 1, 100)])).unwrap();
        assert_eq!(
            tight.scratch_logical_block_range(1),
            Err(ScratchRangeError::NoGapBeforeFirstPartition {
                first_logical_block_address: 1
            })
        );
        let at_zero = MasterBootRecord::parse(&sector(&[(0x0b, 0, 100)])).unwrap();
        assert_eq!(
            at_zero.scratch_logical_block_range(1),
            Err(ScratchRangeError::NoGapBeforeFirstPartition {
                first_logical_block_address: 0
            })
        );
        let empty = MasterBootRecord::parse(&sector(&[])).unwrap();
        assert_eq!(
            empty.scratch_logical_block_range(1),
            Err(ScratchRangeError::NoPartitions)
        );
        let master_boot_record = MasterBootRecord::parse(&sector(&[(0x0b, 2048, 100)])).unwrap();
        assert_eq!(
            master_boot_record.scratch_logical_block_range(0),
            Err(ScratchRangeError::ZeroLogicalBlocks)
        );
    }

    /// A typed record with no blocks may be ignored by a reader (UEFI 2.10 section 5.2.1), so it
    /// neither protects a `GPT` disk nor takes the gap from a real partition beside it.
    #[test]
    fn a_zero_length_protective_record_leaves_the_scratch_range() {
        let master_boot_record = MasterBootRecord::parse(&sector(&[
            (PROTECTIVE_OPERATING_SYSTEM_TYPE, 1, 0),
            (0x0b, 2048, 100),
        ]))
        .unwrap();
        let range = master_boot_record.scratch_logical_block_range(8).unwrap();
        assert_eq!(range.first_logical_block_address(), 2040);
        assert_eq!(range.logical_block_count(), 8);
    }

    #[test]
    fn unused_entries_with_a_start_do_not_count() {
        // Type 0 with a start of 16 is an unused slot, not a partition at 16.
        let master_boot_record =
            MasterBootRecord::parse(&sector(&[(0, 16, 100), (0x0b, 2048, 100)])).unwrap();
        let range = master_boot_record.scratch_logical_block_range(4).unwrap();
        assert_eq!(range.first_logical_block_address(), 2044);
        assert_eq!(range.logical_block_count(), 4);
    }

    #[test]
    fn public_types_are_hash_and_equal_values_hash_alike() {
        extern crate std;
        use std::collections::hash_map::DefaultHasher;
        use std::hash::Hasher;
        fn assert_hash<T: core::hash::Hash>() {}
        fn hash<T: core::hash::Hash>(value: &T) -> u64 {
            let mut hasher = DefaultHasher::new();
            value.hash(&mut hasher);
            hasher.finish()
        }
        assert_hash::<PartitionEntry>();
        assert_hash::<MasterBootRecord>();
        assert_hash::<ScratchRange>();
        assert_hash::<SignatureError>();
        assert_hash::<ScratchRangeError>();

        let table = MasterBootRecord::parse(&sector(&[(0x0b, 2048, 100)])).unwrap();
        let same_table = table;
        assert_eq!(hash(&table), hash(&same_table));
        let entry = table.entries()[0];
        let same_entry = entry;
        assert_eq!(hash(&entry), hash(&same_entry));
        let range = table.scratch_logical_block_range(8).unwrap();
        let same_range = range;
        assert_eq!(hash(&range), hash(&same_range));
        let signature = MasterBootRecord::parse(&[0u8; 512]).unwrap_err();
        let same_signature = signature;
        assert_eq!(hash(&signature), hash(&same_signature));
        let scratch_error = ScratchRangeError::NoPartitions;
        let same_scratch_error = scratch_error;
        assert_eq!(hash(&scratch_error), hash(&same_scratch_error));
    }

    #[test]
    fn each_scratch_range_error_says_what_it_is() {
        extern crate std;
        use std::string::ToString;
        fn assert_error<T: core::error::Error>() {}
        assert_error::<ScratchRangeError>();
        assert_eq!(
            ScratchRangeError::ProtectiveRecord.to_string(),
            "the table has a used protective record"
        );
        assert_eq!(
            ScratchRangeError::NoPartitions.to_string(),
            "the table has no used partition"
        );
        assert_eq!(
            ScratchRangeError::NoGapBeforeFirstPartition {
                first_logical_block_address: 5
            }
            .to_string(),
            "the first used partition starts at logical block 5, so there is no gap"
        );
        assert_eq!(
            ScratchRangeError::ZeroLogicalBlocks.to_string(),
            "the request asks for zero logical blocks"
        );
    }

    /// Every byte of the start and length words is read, little-endian, from its own entry: the
    /// cylinder head sector (CHS) bytes between them are not.
    #[test]
    fn an_entry_is_read_from_all_four_bytes_of_each_word() {
        let mut s = sector(&[(0, 0, 0), (0x83, 0x1234_5678, 0x0abc_def0)]);
        // CHS end address bytes (offsets 5 to 7) set, so a misplaced read cannot pass by zeros.
        s[446 + 16 + 5..446 + 16 + 8].copy_from_slice(&[0xfe, 0xff, 0xff]);
        let table = MasterBootRecord::parse(&s).unwrap();
        let e = table.entries()[1];
        assert_eq!(
            (
                e.kind(),
                e.first_logical_block_address(),
                e.logical_block_count()
            ),
            (0x83, 0x1234_5678, 0x0abc_def0)
        );
    }

    #[test]
    fn a_partition_contains_its_own_blocks_and_no_others() {
        let e = PartitionEntry {
            kind: 0x0b,
            first_logical_block_address: 100,
            logical_block_count: 50,
        };
        assert!(!e.contains(99));
        assert!(e.contains(100));
        assert!(e.contains(149));
        assert!(!e.contains(150));
        // An unused slot contains nothing, whatever its start says.
        assert!(!PartitionEntry { kind: 0, ..e }.contains(120));
        // The end is computed in 64 bits, so an entry crossing 2^32 still contains its tail.
        let high = PartitionEntry {
            kind: 0x83,
            first_logical_block_address: u32::MAX - 1,
            logical_block_count: 10,
        };
        assert!(high.contains(u64::from(u32::MAX) + 5));
        assert!(!high.contains(u64::from(u32::MAX) + 9));
    }
}

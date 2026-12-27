//! **The record itself**: the four primary partition entries parsed from sector 0, and the
//! logical blocks before the first partition that belong to none of them.

use crate::MASTER_BOOT_RECORD_SIGNATURE;
use crate::protective::PROTECTIVE_OPERATING_SYSTEM_TYPE;

/// One of the four primary partition entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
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
    #[must_use]
    pub const fn is_used(&self) -> bool {
        self.kind != 0 && self.logical_block_count != 0
    }

    /// Does this partition contain the logical block `block`? Computed in 64 bits, so an entry
    /// whose end passes 2^32 still contains what it claims to.
    #[must_use]
    pub const fn contains(&self, block: u64) -> bool {
        self.is_used()
            && block >= self.first_logical_block_address as u64
            && block < self.first_logical_block_address as u64 + self.logical_block_count as u64
    }
}

/// Sector 0 does not end in the MBR signature.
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
#[doc(alias = "mbr")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    /// assert_eq!(mbr.scratch_logical_block_range(8), Some((2040, 8)));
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

    /// **Up to `want` logical blocks that belong to no partition**: `(first, count)`, ending before
    /// the first used partition, starting no lower than logical block 1, `count` between 1 and
    /// `want`. `None` for a protective MBR, a table with no partitions, a first partition at block 0
    /// or 1, or `want` of 0.
    ///
    /// The blocks may still be in use: a bootloader, firmware or other program may keep data there,
    /// so the caller must know that nothing else lives in the gap before writing.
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
    /// let table = MasterBootRecord::parse(&sector)?;
    /// assert_eq!(table.scratch_logical_block_range(8), Some((2040, 8)));
    /// # Ok::<(), Box<dyn core::error::Error>>(())
    /// ```
    #[must_use]
    pub fn scratch_logical_block_range(&self, want: u32) -> Option<(u32, u32)> {
        if want == 0
            || self
                .entries
                .iter()
                .any(|e| e.is_used() && e.kind == PROTECTIVE_OPERATING_SYSTEM_TYPE)
        {
            return None;
        }
        let first = self.first_start()?;
        // The gap is [1, first); empty when first is 0 or 1.
        let gap = first.checked_sub(1)?;
        if gap == 0 {
            return None;
        }
        let count = if want < gap { want } else { gap };
        Some((first - count, count))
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
        assert_eq!(
            master_boot_record.scratch_logical_block_range(8),
            Some((2040, 8))
        );
        // A gap smaller than the ask is used whole, and never reaches block 0.
        let master_boot_record = MasterBootRecord::parse(&sector(&[(0x0b, 4, 100)])).unwrap();
        assert_eq!(
            master_boot_record.scratch_logical_block_range(8),
            Some((1, 3))
        );
    }

    #[test]
    fn a_protective_master_boot_record_or_a_partition_at_block_one_has_no_scratch() {
        let protective =
            MasterBootRecord::parse(&sector(&[(PROTECTIVE_OPERATING_SYSTEM_TYPE, 1, u32::MAX)]))
                .unwrap();
        assert_eq!(protective.scratch_logical_block_range(1), None);
        let tight = MasterBootRecord::parse(&sector(&[(0x0b, 1, 100)])).unwrap();
        assert_eq!(tight.scratch_logical_block_range(1), None);
        let empty = MasterBootRecord::parse(&sector(&[])).unwrap();
        assert_eq!(empty.scratch_logical_block_range(1), None);
        let master_boot_record = MasterBootRecord::parse(&sector(&[(0x0b, 2048, 100)])).unwrap();
        assert_eq!(master_boot_record.scratch_logical_block_range(0), None);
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
        assert_eq!(
            master_boot_record.scratch_logical_block_range(8),
            Some((2040, 8))
        );
    }

    #[test]
    fn unused_entries_with_a_start_do_not_count() {
        // Type 0 with a start of 16 is an unused slot, not a partition at 16.
        let master_boot_record =
            MasterBootRecord::parse(&sector(&[(0, 16, 100), (0x0b, 2048, 100)])).unwrap();
        assert_eq!(
            master_boot_record.scratch_logical_block_range(4),
            Some((2044, 4))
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

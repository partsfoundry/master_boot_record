# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## Unreleased

- Make `MasterBootRecord::parse` return `Result<MasterBootRecord, SignatureError>`, so a caller
  learns the two bytes that the sector holds.
- Make `scratch_logical_block_range` return `Result<ScratchRange, ScratchRangeError>`, so a caller
  learns why it gets no range and cannot swap the first block and the count.
- Make the fields of `MasterBootRecord` and `PartitionEntry` private, with a `const` accessor for
  each.
- Give `protective::ValidateError`'s `Signature`, `StartLogicalBlockAddress` and `SizeBlocks` a
  named `found` field, and mark its data variants `#[non_exhaustive]`.
- Derive `Hash` on every public value and error type.

## 0.1.0-pre.1

- First version.
- Rename the public error type `protective::Problem` to `protective::ValidateError` before the
  first publish, with no alias for the old name.
- Rename the variant `protective::ValidateError::ExtraRecord` to `DuplicateRecord` before the first
  publish, with no alias for the old name. It keeps its `index` field.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.

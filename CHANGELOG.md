# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## 0.1.0-pre.1

- First version.
- Rename the public error type `protective::Problem` to `protective::ValidateError` before the
  first publish, with no alias for the old name.
- Rename the variant `protective::ValidateError::ExtraRecord` to `DuplicateRecord` before the first
  publish, with no alias for the old name. It keeps its `index` field.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.

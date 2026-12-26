# Security policy

A security report here is about shipped code: a way to make the crate corrupt memory it confines,
spend unbounded resources, or verify a property that does not hold. Report through GitHub's
private vulnerability reporting, which this repository has enabled. What you get back is a real
person reading the report, not a triage queue.

Two facts about how this code is written are worth knowing before you read it. Most of it was
written by AI agents working in parallel, with one human reviewing the design and the
outcomes. And every property the crate claims is a Kani harness in the tree, with a falsification
patch that shows what turns it red; a report that contradicts a harness is also a bug in the
harness, and both halves are interesting.

## Supported versions

Until the first release on crates.io, the supported version is the newest commit on `main`. A fix
lands as a commit there. A git dependency that names no revision takes it with `cargo update`, and
one pinned to a revision or a tag takes it when the pin moves. The crate has no dependency, so
Dependabot proposes only updates to the workflow action pins.

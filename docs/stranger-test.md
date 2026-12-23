# The stranger cadence

The release's whole claim is that a stranger, given this repository and nothing else, can build
the crate and run its proofs from the README alone. An agent with no prior knowledge of the project runs that check on a
cadence, and the weekly `stranger cadence` job fails when the
last run is past 28 days.

What a run is:

1. Start from nothing: a fresh agent with no memory, instructions or other context about the project,
   on a clean stock Ubuntu host, cloning the repository from GitHub. It reads only what a stranger
   finds: this repository, the pages it links to, its public issues, crates.io and docs.rs.
2. Follow the README and nothing else: build, test, and run the proofs.
   The README must name the build and test commands (with any feature a test target needs), the
   bare-metal build with `rustup target add`, the Kani install before the first `cargo kani`, how
   long the proofs take and how to run one harness, what a passing run prints that looks alarming,
   how to run and revert one falsification patch, and how to check the minimum Rust version.
   Each one it lacks is a finding.
3. Note every place the README lied, omitted, or assumed. Those are findings against the README,
   not against the stranger.
4. Commit the agent's report unchanged as `docs/stranger-test-runs/YYYY-MM-DD.md`, record its date
   on the line below, and add a paragraph after that line that begins `Result of that run:`, states
   the outcome in a sentence and links the report. Each finding becomes an issue only when it
   gives a wrong result, is a security matter or blocks other work, and otherwise goes on the
   repository's cleanup issue, the one open issue titled `Cleanup: small findings` (open it if
   there is none). Report a vulnerability privately, as `SECURITY.md` says, never in a public
   issue; when the report describes one, record the date now, and commit and link the report only
   after the release that fixes it. Link each public issue from that paragraph. The report sits in
   its own folder because the prose gates read `docs/*.md` only, and the standalone vocabulary and
   spelling checks skip `docs/stranger-test-runs/`; a report kept unchanged is not written to pass
   them.

Last run: 2026-12-23

Result of that run: the stranger built the crate for the host and the three bare-metal targets,
verified the three Kani harnesses, turned all three falsification patches red and ran the fuzz
target. `cargo test` needed a C linker, the memory measurement needed the `time` package, and the
Rust 1.88 bare-metal builds needed their targets added, and the README named none of the three. The
report is [docs/stranger-test-runs/2026-12-23.md](stranger-test-runs/2026-12-23.md), and it holds 19
findings. The change that records this run fixes findings 9 and 19 and the findings of these issues:
[#9](https://github.com/partsfoundry/master_boot_record/issues/9), [#10](https://github.com/partsfoundry/master_boot_record/issues/10), [#11](https://github.com/partsfoundry/master_boot_record/issues/11),
[#12](https://github.com/partsfoundry/master_boot_record/issues/12), [#13](https://github.com/partsfoundry/master_boot_record/issues/13), [#14](https://github.com/partsfoundry/master_boot_record/issues/14),
[#15](https://github.com/partsfoundry/master_boot_record/issues/15), [#16](https://github.com/partsfoundry/master_boot_record/issues/16), [#17](https://github.com/partsfoundry/master_boot_record/issues/17),
[#18](https://github.com/partsfoundry/master_boot_record/issues/18), [#20](https://github.com/partsfoundry/master_boot_record/issues/20) and [#21](https://github.com/partsfoundry/master_boot_record/issues/21).
It leaves finding 14 to [#19](https://github.com/partsfoundry/master_boot_record/issues/19) and findings 7, 13, 17 and 18 to
[#22](https://github.com/partsfoundry/master_boot_record/issues/22).

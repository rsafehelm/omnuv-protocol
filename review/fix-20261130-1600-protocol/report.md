# Protocol audit for fix-20261130-1600-protocol

## Summary

All five baseline checks passed at v0.31.1 (1a7afc6). The public wire contract lacks three pieces of information required by the operator's decisions recorded in omnuv at b54ed6c4. The current provider checkout is 85fcd68.

## Findings

| Finding | Severity | Evidence at baseline | Planned change |
|---|---|---|---|
| R3 | High | Core TODO lines 21 and 488. Only GPU allocations carry a node in InstanceSpec. CPU-only placement can use capacity on a different node from the reservation. | Add an optional opaque node target and a typed placement refusal. Identify agents that enforce the target. |
| R13 | High | Core TODO lines 33 and 490. NodeInventory reports capacity and aggregate commitments. The restore decision in core/src/restore.rs:196 requires a node name and numeric VMID. | Carry a provider-scoped, lifetime-stable opaque reference for each marketplace guest in node inventory. Distinguish an unavailable listing from a successful empty listing. |
| R1439 | Medium | Core TODO lines 34 and 1472 (original item 1439). Observation::supersedes at src/lib.rs:1973 compares clocks across processes. Migration 0164 waits for two minutes of silence when clocks run backwards. | Carry a Core-issued generation in the accepted handshake and its echo on agent reports. Order issued generations before using within-process sequence. Retain legacy reads. |

## By area

Placement affects the reservation Core constructs in onv-core-workers and the candidate loop in omnuv-provider/src/instance.rs:696. Inventory and adoption meet at the agent's claimed-guest survey and Core's unknown-guest decision. Report ordering spans the handshake, the report senders and Core's transactional observation writer.

## Baseline

Atlas ran each command from this worktree on 30 November 2026. Rust artifacts, disposable consumer workspaces and command logs used the run's disk cache.

```sh
cd /home/rmartins/orca/workspaces/omnuv-protocol/fix-20261130-1600-protocol
export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$HOME/.cache/claude-build/fix-20261130-1600-protocol/target"
export TMPDIR="$HOME/.cache/claude-build/fix-20261130-1600-protocol/baseline"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 PYTHONDONTWRITEBYTECODE=1
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
python3 -m unittest discover -s tests -p 'test_*.py'
python3 check-consumers.py --offline --core /home/rmartins/omnuv --provider /home/rmartins/omnuv-provider
```

| Start UTC | Stage | Seconds | Outcome |
|---|---|---:|---|
| 15:15:31 | Build | 4.81 | Pass |
| 15:15:35 | Rust tests | 3.96 | 84 passed |
| 15:15:39 | Clippy | 4.26 | Pass |
| 15:15:44 | Python tests | 4.44 | 4 passed |
| 15:15:48 | Consumer check | 116.21 | Core compiled with its tests and the provider workspace tests passed |

## Overall verdict

Implement the three protocol decisions with release-to-candidate and candidate-to-release tests. Previous releases bumped the crate's minor version for new fields on types constructed by Rust literals. Both consumers use such literals. A direct field addition requires coordinated source updates for the release check to stay green.

## Confidence

High for the existing wire and Rust source shapes. End-to-end placement, adoption and database ordering depend on changes in omnuv and omnuv-provider.

## Fix log

Three protocol findings fixed. The combined release gate failed on both read-only consumers. The coordinator approved direct fields and recording the Rust source changes for consumer adoption. The crate version is 0.8.0, wire version 6 and minimum version 5. The only dependency addition is the requested test-only pin to v0.31.1 at 1a7afc6. No tag or container was created.

| Finding | Protocol result | Test and negative control |
|---|---|---|
| R3 | Fixed in cd83de5. InstanceSpec.target_node carries the booking, the target-node capability identifies enforcing agents, and TargetNodeUnavailable names the refusal. | Renaming the target and refusal wire keys failed both tests. The released agent preserves the entire CPU-only view, and the released Core preserves the error row while mapping the new outcome to Unknown. |
| R13 | Fixed in 2124cf6. NodeInventory.guest_refs carries provider-scoped opaque strings for marketplace guests. An omitted list represents unavailable evidence. An empty list represents a completed survey. | Suppressing serialization failed on the empty list, with null where an array was expected. Restored tests exchange absent, empty and populated lists, including Unicode and leading zeroes. |
| R1439 | Fixed in a5ab652. HandshakeAccepted.core_generation supplies the process generation and all four agent report bodies echo it. StatusReport.supersedes compares issued generations, then sequence within one generation. Legacy live observations keep their existing comparison. | Suppressing the scrub echo failed with null instead of 41. Disabling cross-generation supersession failed on a restarted process with both a lower sequence and an earlier clock. The tests also reject a replay, a duplicate and a legacy report after issuance. |

The negative controls ran on Atlas against the candidate with the released crate unchanged. Each mutation was removed and its test passed before the finding's commit. The commands below are the checks run for those controls, in finding order.

```sh
cargo test --test v0_32
cargo test --test v0_32 guest_refs
cargo test --test v0_32
```

### Baseline versus final

| Final start UTC | Check | Seconds | Baseline | Final at a5ab652 |
|---|---|---:|---|---|
| 15:27:20 | Build | 0.03 | Pass | Pass, cached |
| 15:27:20 | Rust tests | 2.57 | 84 passed | 89 passed |
| 15:27:22 | Clippy, warnings denied | 4.43 | Pass | Pass |
| 15:27:27 | Python tests | 4.86 | 4 passed | 4 passed |
| 15:27:31 | Consumer check | 42.89 | Both passed | Both failed to compile, exit 1 |

The consumer check verified all 35 Core and nine provider edges against the candidate. Each workspace preserved two legacy edges. Cargo then reported E0063, missing fields in exhaustive struct initializers. Baking an optional field into Rust changes the source needed to construct that struct, even when the serialized field can be omitted. Both Cargo builds exited 101. The compiler's distinct first-pass locations are listed below. Further crates or tests may run only after those errors are fixed.

| Needs | Compiler locations in that repository | Missing field |
|---|---|---|
| omnuv | tests/fakecore/src/golden.rs:97 | target_node |
| omnuv | tests/fakecore/src/golden.rs:221 | guest_refs |
| omnuv | tests/fakecore/src/golden.rs:209, :254, :266, :417, :429, :464 and tests/fakecore/src/provider.rs:287 | core_generation |
| omnuv-provider | src/instance.rs:4235 | target_node |
| omnuv-provider | src/proxmox.rs:1462 | guest_refs |
| omnuv-provider | src/proxmox.rs:1515 and src/agent.rs:689, :4477, :4524 | core_generation |

**End-to-end adoption remains open in both consumers.**

- R3 needs omnuv to gate bookings on target-node support and populate the booked node at crates/onv-core-workers/src/workers.rs:1578. It needs omnuv-provider to enforce that node during create at src/instance.rs:700 and return the typed outcome on refusal.
- R13 needs omnuv-provider to mint, persist and survey stable marketplace guest references at src/proxmox.rs:1462 and correlate its guest findings at src/survey.rs:145. It needs omnuv to store the references and use provider plus guest reference in src/core/src/restore.rs:196, the adoption SQL and its caller.
- R1439 needs omnuv to issue and persist the active generation at crates/onv-core-provider-api/src/provider_api.rs:315, validate the echo on ingress and replace the 0164 ordering path for capable sessions at crates/onv-core-workers/src/workers.rs:2099. It needs omnuv-provider to retain the reply at src/agent.rs:3614 and echo it on heartbeat, inventory, normal and restore status, and scrub reports (including the local scrub body at src/agent.rs:1179). Both sides must recognize the new handshake capabilities.

Final verification used a run-local Cargo Git cache seeded from the already-released local tag. All commands ran on Atlas with the same profile, offline and target settings shown in the baseline.

```sh
cd /home/rmartins/orca/workspaces/omnuv-protocol/fix-20261130-1600-protocol
export CARGO_HOME="$HOME/.cache/claude-build/fix-20261130-1600-protocol/cargo"
export TMPDIR="$HOME/.cache/claude-build/fix-20261130-1600-protocol/final"
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
python3 -m unittest discover -s tests -p 'test_*.py'
python3 check-consumers.py --offline --core /home/rmartins/omnuv --provider /home/rmartins/omnuv-provider
```

Through 15:28:15 UTC, just after final verification, the session recorded 794.5 seconds since dispatch. Synchronous tool calls accounted for 27.5 seconds, the coordinator handoff for 7.9 seconds and the remaining session time for 759.1 seconds. Asynchronous builds overlap that last interval. The slowest stage was the 116.21-second baseline consumer check.

## Coordinator's change after review (30 November 2026)

R13's `NodeInventory.guest_refs` (a bare list of strings) became `NodeInventory.guests: Option<Vec<ObservedGuest>>`: each guest's opaque `reference` travels with the evidence restore and adoption read today from a Proxmox-specific `pvesh` read (its claim, the marketplace id its tag or stamp names, its size, its overlay label). A bare list could say that references exist, not which guest each belongs to. `observed_guests_carry_opaque_references_and_listing_completeness` covers absent, empty and populated lists both ways against v0.31.1; with `skip_serializing_if` taken off `marketplace_id` it fails (absent evidence written as null), and passes restored. Consumers adopt `guests` and `ObservedGuest` in place of `guest_refs`.

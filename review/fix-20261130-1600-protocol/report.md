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

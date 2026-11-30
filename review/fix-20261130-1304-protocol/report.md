# Protocol queue audit · fix-20261130-1304-protocol

## Summary

Two protocol changes can be proved on Atlas. The public hostname documentation directs a reader to revoke a peer by its label. The compatibility suite exercises an older release, while Core and the provider both pin v0.31.0. The ten queue references below use omnuv TODO.md at 14d53f63 and were classified as Sibling by the 0710 audit. Source revisions inspected were protocol 773d91b, omnuv 1615920c and provider f38296c.

## Findings

| Finding | Severity | TODO line | Evidence and planned disposition |
|---|---|---:|---|
| R1 | Low | 82 | The polling and configuration-hash fields shipped. Core still compiles its retention policy into the binary at src/core/src/lifetime.rs:225. The edge tunables are documented as built in the runtime-configuration plan. Leave runtime loading, validation and packaging to omnuv. |
| R2 | Medium | 93 | WorkerStatus already supplies retryable at src/lib.rs:1577. Re-driving an impossible worker and changing the relationship between the poll and per-attempt deadlines are decisions in omnuv's onv-core-workers resolver and report handler. Leave them there. |
| R3 | Medium | 100 | Placement step 1 needs omnuv-provider to collect declared traits and omnuv to validate, persist and withdraw the agent's readings. Adding an InventoryReport field alone would also break consumer struct literals. Step 5 involves the console, client and recipes. Defer coordinated work. |
| R4 | Medium | 310 | The field docs at src/lib.rs:1117 direct revocation by hostname, which can be reused. Correct that protocol sub-item and check the rendered field documentation against its former wording. The terminal, desktop and remaining console actions require their owning repositories. |
| R5 | Medium | 369 | MachineJoin is written by omnuv-provider in crates/onv-generators/src/windows.rs:109 and read by omnuv-client in tunnel/machine.go. Those programs must agree on a backward-compatible port and external-address mapping and apply it in machine mode. Skip the Windows opening here. |
| R6 | Medium | 852 | Core sends AgentSettings, and its heartbeat handler persists the acknowledged hash in onv-core-provider-api/src/provider_api.rs:582. A lower offline_after must stay pending in omnuv until every online agent acknowledges the matching interval. No wire field is missing. |
| R7 | Medium | 1427 | corroborate checks the port but reports a refusal as Down. Corroboration has no serde fallback at src/lib.rs:3206. Core exhaustively matches it in both onv-core-endpoints and onv-core-topology. A new emitted variant would break released readers. Defer until omnuv can consume and expose the distinction compatibly. |
| R8 | Medium | 1439 | Observation::supersedes uses only collection time between generations. Core compares it against SQL for 27 live-report pairings and separately tests migration 0164's two-minute stale exception. Keep this policy as the coordinator directed. A replacement requires an operator decision and three repositories. |
| R9 | Medium | 1793 | The v0.28.0 contract already includes Handshake, HandshakeAccepted, StatusOutcome::Deleted and legacy deletion words. Core stamps full and unchanged views with the agreed version, and the agent accepts the supported range. Check existing evidence and dispute the stale finding. |
| R10 | Medium | 3027 | tests/contract.rs and tests/v0_28.rs cover frozen payloads, version negotiation and the v0.27.0 reader. Add a test-only pin to v0.31.0 to exercise the actual last release in both directions, including model sets, sealed recipe files and lease headers. Keep application-level mixed-release runs distinct in the queue. |

## By area

- Correctness covers retries, declared traits, settings acknowledgements, refusal reporting, report ordering and negotiated versions.
- Security covers peer identity and Windows opening configuration.
- Maintainability covers runtime configuration and a compatibility check against an independently compiled release. No performance finding arose.

## Baseline

Run on Atlas in this worktree on 2026-11-30. The environment placed Rust output and the consumer check's disposable copies on disk and forced cached dependencies.

```sh
cd /home/rmartins/orca/workspaces/omnuv-protocol/fix-20261130-1304-protocol
export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$HOME/.cache/claude-build/fix-20261130-1304-protocol/target" TMPDIR="$HOME/.cache/claude-build/fix-20261130-1304-protocol" CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 PYTHONDONTWRITEBYTECODE=1
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
python3 -m unittest discover -s tests -p 'test_*.py'
python3 check-consumers.py --offline --core /home/rmartins/omnuv --provider /home/rmartins/omnuv-provider
```

| Start UTC | Check | Seconds | Result |
|---|---|---:|---|
| 13:06:02 | Build | 4.72 | Pass |
| 13:06:07 | Rust tests | 3.34 | Pass, 52 unit and 28 contract tests |
| 13:06:10 | Clippy | 3.72 | Pass |
| 13:06:14 | Python tests | 4.41 | Pass, four tests |
| 13:06:18 | Consumer script | 100.73 | Core pass, provider fail. Both dependency graphs selected the candidate and preserved their two legacy edges. |

The provider fixture returned an object for the mock node's VM listing, which expected a sequence. The test then reported the following assertion at agent.rs:2267. The log establishes both observations, but does not establish their causal connection.

```text
a pass that read step 1 of 3 left the next look to the poll
test result: FAILED. 312 passed; 1 failed
```

## Overall verdict

Request changes for R4 and R10's protocol coverage. Keep the product-level items open where the responsible consumer or a policy decision is required.

## Confidence

High for the wire types, published API and local tests. Consumer inspection identifies where changes belong. A mixed-version application run and a Windows guest opening were outside this protocol-only run.

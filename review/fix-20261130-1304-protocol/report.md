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

## Fix log

Two protocol findings fixed, seven deferred and one disputed. The queue column gives the disposition of the whole item independently of the protocol finding.

| Finding | TODO line | Protocol outcome | Queue disposition and evidence |
|---|---:|---|---|
| R1 | 82 | Not fixed | Keep open for omnuv. Load the lifetime policy at runtime, validate its contents and install it with Core. The agent's wire hash and desired polling interval already have contract tests. |
| R2 | 93 | Not fixed | Keep open for omnuv. Its worker resolver must use non-retryable evidence when deciding whether to re-drive. Replacing per-attempt re-drives also requires a Core policy and resolver tests. |
| R3 | 100 | Not fixed | Keep open for omnuv-provider and omnuv. Collect traits in provider inventory, reconcile reports against allowed criteria in Core, then cover the buyer-facing clients and placement proof. Coordinate the field with the existing consumer literals. |
| R4 | 310 | Fixed in 24cb625 | Mark the hostname documentation sub-item done. The terminal and desktop client still own ID-based selection and connection paths, and the consoles belong to omnuv. Keep the parent open. |
| R5 | 369 | Not fixed | Keep open for omnuv-provider and omnuv-client. The Windows generator must write the versioned join file and the tunnel must read and apply it while accepting v1. This is a separate contract from Core–agent desired state. |
| R6 | 852 | Not fixed | Keep open for omnuv. Gate activation of the smaller threshold on the recorded acknowledgements at the matching hash. Test an online provider with a stale hash and one with the matching hash. |
| R7 | 1427 | Not fixed | Keep open for omnuv and protocol. Report refused distinctly in both Core projections and agree how to expose it to compatible readers. Adding a variant directly would break both Rust matches and older deserializers. The port matching test already passes. |
| R8 | 1439 | Not fixed | Keep open for an operator decision. Retain 0164 for now. For a Core-issued generation, protocol would define the token and legacy behavior, Core would mint and persist it and order observations transactionally, and the provider would bind reports to the token from its handshake. |
| R9 | 1793 | Disputed | The cited deletion sentinel, handshake and per-reconcile version mismatch are already addressed. The agent constructs the public handshake, decodes its public reply and passed its negotiated-range and typed-deletion tests during the baseline consumer run. Core's agreed_version feeds both desired-state paths. A separate GPU inventory guard still requires an exact version in omnuv-provider/src/proxmox.rs:390. This audit does not certify that path on protocol 5. |
| R10 | 3027 | Fixed in fd13460 for the released types | Mark the v0.31.0 protocol compatibility tests done. Both consumer directions retain populated fields. Keep the full L2 item open pending application-level evidence for the selected releases. The binary harness in omnuv/tests/phase8_binaries.py takes separately built old and new Core and agent executables. |

### Regression evidence

**R4.** The rendered hostname field from the audit commit failed the targeted documentation assertion. It told the reader to “revoke the right one” using the listing. The corrected field passed. The check below reproduces the assertion on either revision. Both rustdoc runs also reported the pre-existing unresolved RecipeImage::os_family link at src/lib.rs:781.

```sh
cargo doc --no-deps
python3 - <<'PY'
from pathlib import Path
import os
page = Path(os.environ["CARGO_TARGET_DIR"]) / "doc/omnuv_protocol/struct.OverlayEnrolment.html"
field = page.read_text().split('id="structfield.hostname"', 1)[1].split("</div>", 1)[0].lower()
assert "stored peer id" in field and "revoke the right one" not in field, field
PY
```

**R10.** Four synthetic substitutions were applied to the candidate alone. Each failed its corresponding test against the unmodified, tagged v0.31.0 crate. The same command passed four of four after restoration.

```sh
cargo test --test v0_31
```

| Substitution | Failed test |
|---|---|
| Rename the candidate's sealed_file wire key to sealed | desired_state_preserves_the_model_set_and_sealed_file |
| Rename held_model_sets to held_sets | inventory_preserves_the_model_set_and_its_distinct_image_digest |
| Rename refusal_codes to codes | control_messages_survive_a_mixed_release_exchange |
| Shorten the acknowledgement header to onv-lease-ack | released_consumers_recognize_lease_headers_and_secret_file_capability |

The only dependency addition is the v031 dev-dependency. It builds the release serializer and deserializer independently of the candidate. Existing consumers still pin the same tag. Recommended release if published on its own: **v0.31.1**, a documentation and test patch. The crate API and wire formats are unchanged. No bump, tag, deployment or container was created.

### Baseline versus final verification

All five final checks passed on Atlas at fd13460. The Rust build reused unchanged production artifacts. The consumer script built each workspace in a fresh checkout and target directory. No baseline pass regressed.

| Final start UTC | Check | Seconds | Baseline | Final |
|---|---|---:|---|---|
| 13:12:47 | Build | 0.03 | Pass | Pass |
| 13:12:47 | Rust tests | 2.59 | 80 passed | 84 passed |
| 13:12:49 | Clippy, all targets and warnings denied | 2.73 | Pass | Pass |
| 13:12:52 | Python release-check tests | 4.53 | 4 passed | 4 passed |
| 13:12:56 | Consumer script | 114.20 | Core pass, provider install-watch assertion failed | Both passed, including the same install-watch test |

The final script verified 35 Core and nine provider dependencies against the candidate, and two legacy edges in each workspace. It compiled all Core test targets and ran the provider workspace tests. The baseline provider failure was intermittent across these two runs. Its cause remains unproven.

Final commands from the same working directory, after setting the baseline environment above. A fresh temp directory kept files from the first provider test run out of the second.

```sh
export TMPDIR="$HOME/.cache/claude-build/fix-20261130-1304-protocol/final"
mkdir -p "$TMPDIR"
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
python3 -m unittest discover -s tests -p 'test_*.py'
python3 check-consumers.py --offline --core /home/rmartins/omnuv --provider /home/rmartins/omnuv-provider
```

Through the final verification result at 13:14:51 UTC, the worker session recorded 572.3 seconds from the initial prompt, 30.2 seconds waiting on foreground tool calls and 542.1 seconds between them. The two consumer builds ran asynchronously during those intervals. Their individual wall times are in the tables above.

# omnuv-protocol

The versioned wire contract between **Omnuv Core** and an **Omnuv Provider
Agent**. It describes resource semantics and nothing else: no pricing, no
provider ranking, no scheduling policy. Both sides depend on this crate and
neither imports the other's source.

That separation is the point. A provider runs software that can create virtual
machines, attach their GPUs and configure their networking, and they should be
able to read it. This crate is the boundary that makes the rest of the agent
publishable.

Provider-local identifiers — hypervisor node names, PCI addresses, machine ids —
cross this boundary only as opaque strings. Core stores them so an agent can
recover state after a restart, and never parses or branches on their contents.

## Using it

```toml
[dependencies]
omnuv-protocol = { git = "https://github.com/rsafehelm/omnuv-protocol", tag = "v0.31.1" }
```

The **tag** is the release a consumer pins (`v0.31.1` is the latest release); the crate's own
`version` in Cargo.toml moves separately and more slowly. v0.32.0 uses `0.8.0` because public struct literals gain fields; v0.33.0 uses `0.9.0`, adding `InventoryReport.host_prefixes` (the host's own network prefixes, for Core's CIDR-collision guard; `None` from an older agent). v0.34.0 uses `0.10.0`, adding `InstanceSpec.rank_generation` and `InstanceStatus.applied_rank_generation` (a member of a model on several machines, told its rank table's generation and reporting the one its guest holds; `None` from either side's older release). It was `0.7.1` at
`v0.31.0`, adding durable run-lease offer and acknowledgement headers (Core
requires acknowledgement before failover; older agents remain ineligible);
`0.7.0` at
`v0.30.0`, because `RecipeSpec`, which a consumer builds by literal, gained
`sealed_file` (a file of secrets for a recipe's steps, written at first boot
and never printed; the capability `secret-file`); `0.6.0` at
`v0.29.0`, because `InventoryReport`, which a consumer builds by literal,
gained `held_model_sets`; `0.5.0` at
`v0.28.0`, because structs a consumer builds by literal gained fields
(`DesiredState`, `Heartbeat`, `ImageArtefact`, `HeldImage`,
`InferenceWorkerSpec`, `InstanceStatus`, `WorkerStatus`) and `Lifecycle` and
`CheckKind` gained an `Unknown` an exhaustive match must name; `0.4.0` at
`v0.24.0`, because `InstanceStatus` gained `ready_to_start` and has no
`Default`; `0.3.0` at `v0.23.0`, a minor bump because `DesiredState` gained `poll_interval_secs` and
has no `Default`, so a consumer's struct literal stops compiling until it
names the field; it was `0.2.0` at `v0.22.0`, because the new `Unknown`
variants broke an exhaustive match. Pin the tag. `PROTOCOL_VERSION` is a third
number, the wire's, and none of these changes moved it: all are additive on the
wire.

Since `v0.28.0` the crate also carries the control plane that lived in hand
copies beside it: the handshake and its answer, the route paths, the five
`onv-*` headers, the capability names, the refusal body and its codes with
what each answer means per route (`answer_means`), the scrub exchange and the
scrub program's report, the leave body, and the MAC derivation.

## Versioning

`PROTOCOL_VERSION` is bumped on any breaking change to the message shapes.
Additive fields carrying `#[serde(default)]` do not bump it, because an older
peer ignores them and a newer one fills them in.

A new **variant** is additive too, for the enums that carry `Unknown`:
the six a peer reports state in (`InstanceState`, `WorkerState`,
`WorkloadHealth`, `ModelStage`, `CheckResult`, `ProbeOutcome`), and since
`v0.28.0` `CheckKind`, `Lifecycle` (an `Unknown` destination is acted on not at
all), `StatusOutcome`, `ScrubOutcome` and `RefusalCode`. Each has an `Unknown` marked `#[serde(other)]`, so an older
peer reads a variant it has never seen as `Unknown`, one row it does not
understand, and does not reject the whole report. `Unknown` is never sent:
it means "not understood", and a consumer must not conclude anything from it.
Any other enum still needs a `PROTOCOL_VERSION` bump for a new variant.

## Before a tag

This crate's own checks (build, test, clippy) run from omnuv, as
`deployment/onv check --only protocol`; nothing runs on GitHub since 26
September 2026. They build this crate alone, so the check that matters before
a tag is run by hand: both consumers built against the candidate, without
editing their manifests.

```sh
python3 -m unittest discover -s tests -p 'test_*.py'
python3 check-consumers.py
```

Use `--offline` when dependencies are cached. `--core PATH` and
`--provider PATH` override the sibling repositories. The script copies the
current working files, including uncommitted changes, into disposable Git
copies. It patches only those copies and never restores or writes a source
lockfile or index. Build outputs are isolated too, so an original workspace's
cached test binary cannot stand in for the candidate's. Cargo's downloaded
registry and Git objects remain shared caches.

Both consumers run even if the first fails, and any failed update, dependency
check or build makes the combined exit status nonzero. Core's entire workspace
is compiled with its tests; the provider's entire workspace is tested. Core's
database tests still run through `deployment/onv check`.

Before building, the script inspects Cargo's resolved graph for **every
workspace member**: each modern protocol edge must resolve to the candidate
copy's manifest. Intentional `v027` compatibility dependencies and
`onv-workloadd`'s `v0.27.0` pin must retain their original package identities.
An unused patch or a silently retargeted legacy edge fails the check; reading
Cargo's warning output is no longer the only guard.

An API change (a new variant, a retyped field) shows here as a consumer that
no longer compiles, and has to land in that consumer beside the tag bump.

`cargo test` builds three tagged dev-dependencies. `tests/v0_28.rs` checks
the legacy v0.27.0 payloads. `tests/v0_31.rs` exchanges messages with the
v0.31.0 types pinned by Core and the agent, including model sets and sealed
recipe files, and compares the lease headers and secret-file capability. `tests/v0_32.rs` exchanges the candidate additions with the v0.31.1 release.

`Cargo.lock` is not committed: this is a library, and each consumer's lock
decides the versions it builds with.

## Licence

GNU General Public License, version 3 or later, like the agent that depends on
it.

One consequence is worth stating plainly rather than leaving for somebody to
discover. Omnuv Core links this crate and is not open source. That is consistent
because the GPL's obligations attach to **conveying** a program, and Core is
never conveyed: it runs as a service on infrastructure the marketplace operates,
and nobody receives a copy of it. Running a program is not distributing it.

If Core were ever shipped to run on somebody else's hardware, that would be
distribution, and this licence would then require its source. That is a real
constraint on a future business decision, and it is written here so the decision
is made knowingly.

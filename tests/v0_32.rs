//! Exercise both wire directions against the independently compiled v0.31.1 release.
use omnuv_protocol as now;
use serde::{Serialize, de::DeserializeOwned};

fn exchange<T: DeserializeOwned>(writer: &impl Serialize) -> T {
    serde_json::from_slice(&serde_json::to_vec(writer).unwrap()).unwrap()
}

#[test]
fn cpu_only_target_is_optional_and_ignored_by_the_released_agent() {
    let released: v0311::DesiredState =
        serde_json::from_str(include_str!("golden/v0.28/desired-state.json")).unwrap();
    let mut view: now::DesiredState = exchange(&released);
    let machine = &mut view.instances[0];
    assert!(machine.gpu_local_ids.is_empty());
    assert_eq!(machine.gpu_node, None);
    assert_eq!(machine.target_node, None);
    machine.target_node = Some("node/2".into());

    let wire = serde_json::to_value(&view).unwrap();
    assert_eq!(wire["instances"][0]["target_node"], "node/2");
    assert_eq!(exchange::<now::DesiredState>(&wire), view);
    assert_eq!(exchange::<v0311::DesiredState>(&wire), released);
}

#[test]
fn target_node_refusal_is_typed_and_the_released_core_reads_unknown() {
    let mut released: v0311::StatusReport =
        serde_json::from_str(include_str!("golden/v0.28/status.json")).unwrap();
    let row = &mut released.instances[0];
    row.state = v0311::InstanceState::Error;
    row.outcome = Some(v0311::StatusOutcome::Unplaceable);
    row.message = Some("booked node unavailable".into());
    row.residue.clear();
    let mut report: now::StatusReport = exchange(&released);
    assert_eq!(
        report.instances[0].outcome,
        Some(now::StatusOutcome::Unplaceable)
    );
    report.instances[0].outcome = Some(now::StatusOutcome::TargetNodeUnavailable);

    let wire = serde_json::to_value(&report).unwrap();
    assert_eq!(wire["instances"][0]["outcome"], "target_node_unavailable");
    assert_eq!(exchange::<now::StatusReport>(&wire), report);
    released.instances[0].outcome = Some(v0311::StatusOutcome::Unknown);
    assert_eq!(exchange::<v0311::StatusReport>(&wire), released);
}

#[test]
fn observed_guests_carry_opaque_references_and_listing_completeness() {
    let released: v0311::InventoryReport =
        serde_json::from_str(include_str!("golden/v0.28/inventory.json")).unwrap();
    let mut report: now::InventoryReport = exchange(&released);
    assert_eq!(report.nodes[0].guests, None);
    assert!(
        serde_json::to_value(&report).unwrap()["nodes"][0]
            .get("guests")
            .is_none()
    );

    let guest = |reference: &str, id: Option<&str>, label: Option<&str>| now::ObservedGuest {
        reference: reference.to_owned(),
        claim: "onv-instance".to_owned(),
        marketplace_id: id.map(str::to_owned),
        vcpus: 4,
        memory_mib: 8192,
        disk_gib: 40,
        label: label.map(str::to_owned),
    };
    for guests in [
        vec![],
        vec![
            guest("guest/\u{394} x", Some("bf1da070-a5d2-4257-b033-99c2088d8d3d"), Some("onv-mk-n-i")),
            guest("00017", None, None),
        ],
    ] {
        report.nodes[0].guests = Some(guests.clone());
        let wire = serde_json::to_value(&report).unwrap();
        assert_eq!(wire["nodes"][0]["guests"].as_array().map(Vec::len), Some(guests.len()));
        if let Some(second) = guests.get(1) {
            // Absent evidence stays absent on the wire, not null.
            assert!(wire["nodes"][0]["guests"][1].get("marketplace_id").is_none());
            assert_eq!(wire["nodes"][0]["guests"][1]["reference"], second.reference.as_str());
        }
        assert_eq!(exchange::<now::InventoryReport>(&wire), report);
        assert_eq!(exchange::<v0311::InventoryReport>(&wire), released);
    }
}

#[test]
fn handshake_generation_can_be_echoed_on_every_agent_report() {
    let old: v0311::HandshakeAccepted =
        serde_json::from_str(include_str!("golden/v0.28/handshake-accepted.json")).unwrap();
    let mut reply: now::HandshakeAccepted = exchange(&old);
    assert_eq!(reply.core_generation, None);
    reply.core_generation = Some(41);
    let wire = serde_json::to_value(&reply).unwrap();
    assert_eq!(wire["core_generation"], 41);
    let received: now::HandshakeAccepted = exchange(&wire);
    assert_eq!(received, reply);
    assert_eq!(exchange::<v0311::HandshakeAccepted>(&wire), old);

    macro_rules! echo {
        ($report:ident, $fixture:literal) => {{
            let old: v0311::$report = serde_json::from_str(include_str!($fixture)).unwrap();
            let mut current: now::$report = exchange(&old);
            assert_eq!(current.core_generation, None);
            assert!(
                serde_json::to_value(&current)
                    .unwrap()
                    .get("core_generation")
                    .is_none()
            );
            current.core_generation = received.core_generation;
            let wire = serde_json::to_value(&current).unwrap();
            assert_eq!(wire["core_generation"], 41, "{}", stringify!($report));
            assert_eq!(exchange::<now::$report>(&wire), current);
            assert_eq!(exchange::<v0311::$report>(&wire), old);
        }};
    }
    echo!(Heartbeat, "golden/v0.28/heartbeat.json");
    echo!(InventoryReport, "golden/v0.28/inventory.json");
    echo!(StatusReport, "golden/v0.28/status.json");
    echo!(ScrubReport, "golden/v0.27/scrubs-report.json");
}

#[test]
fn issued_generation_orders_reports_despite_clock_steps_and_sequence_restarts() {
    let status = |core_generation: Option<u64>, generation: u64, sequence: u64, clock: i64| {
        serde_json::from_value::<now::StatusReport>(serde_json::json!({
            "protocol_version": now::PROTOCOL_VERSION,
            "core_generation": core_generation,
            "observation": {
                "generation": generation, "sequence": sequence, "collected_at_unix": clock, "complete": true
            }
        })).unwrap()
    };
    let held = status(Some(7), 900, 10, 100);
    let next = status(Some(8), 1, 0, 50);
    assert!(next.supersedes(&held));
    assert!(!held.supersedes(&next));
    assert!(!held.supersedes(&held));
    assert!(status(Some(7), 1, 11, 50).supersedes(&held));
    assert!(!status(Some(7), 999, 9, 150).supersedes(&held));

    let legacy = status(None, 1, 0, 300);
    assert!(next.supersedes(&legacy));
    assert!(!legacy.supersedes(&next));
    assert!(status(None, 2, 0, 301).supersedes(&legacy));
    assert!(!status(None, 2, 1, 299).supersedes(&legacy));
}

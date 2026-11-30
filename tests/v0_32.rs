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
fn guest_refs_preserve_opaque_identifiers_and_listing_completeness() {
    let released: v0311::InventoryReport =
        serde_json::from_str(include_str!("golden/v0.28/inventory.json")).unwrap();
    let mut report: now::InventoryReport = exchange(&released);
    assert_eq!(report.nodes[0].guest_refs, None);
    assert!(
        serde_json::to_value(&report).unwrap()["nodes"][0]
            .get("guest_refs")
            .is_none()
    );

    for refs in [vec![], vec!["guest/Δ x".to_owned(), "00017".to_owned()]] {
        report.nodes[0].guest_refs = Some(refs.clone());
        let wire = serde_json::to_value(&report).unwrap();
        assert_eq!(wire["nodes"][0]["guest_refs"], serde_json::json!(refs));
        assert_eq!(exchange::<now::InventoryReport>(&wire), report);
        assert_eq!(exchange::<v0311::InventoryReport>(&wire), released);
    }
}

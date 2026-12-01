//! Exercise both wire directions of v0.33.0's `host_prefixes` against the
//! independently compiled v0.32.0 release.
use omnuv_protocol as now;
use serde::{Serialize, de::DeserializeOwned};

fn exchange<T: DeserializeOwned>(writer: &impl Serialize) -> T {
    serde_json::from_slice(&serde_json::to_vec(writer).unwrap()).unwrap()
}

/// A released agent's report reads as `None`: Core keeps what it had, not
/// "the host has none". A new agent's prefixes travel, and the released Core
/// reads the same report with the field ignored.
#[test]
fn host_prefixes_are_optional_and_ignored_by_the_released_core() {
    let released: v032::InventoryReport =
        serde_json::from_str(include_str!("golden/v0.28/inventory.json")).unwrap();
    let mut view: now::InventoryReport = exchange(&released);
    assert_eq!(view.host_prefixes, None, "a released agent's report said something of its prefixes");
    assert!(serde_json::to_value(&view).unwrap().get("host_prefixes").is_none(), "None went on the wire");

    view.host_prefixes = Some(vec!["192.168.100.0/24".into(), "172.28.218.0/24".into()]);
    let wire = serde_json::to_value(&view).unwrap();
    assert_eq!(wire["host_prefixes"][1], "172.28.218.0/24");
    assert_eq!(exchange::<now::InventoryReport>(&wire), view);
    assert_eq!(exchange::<v032::InventoryReport>(&wire), released);

    // A host with none says so, and it is not the same as not saying.
    view.host_prefixes = Some(vec![]);
    let wire = serde_json::to_value(&view).unwrap();
    assert_eq!(wire["host_prefixes"], serde_json::json!([]));
    assert_eq!(exchange::<now::InventoryReport>(&wire).host_prefixes, Some(vec![]));
}

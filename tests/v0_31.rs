//! Compare the candidate with the contract pinned by both released consumers.
//! Only the released reader decides whether candidate output preserved its data.
use omnuv_protocol as now;
use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;

fn exchange<W: Serialize, R: DeserializeOwned>(writer: &W) -> R {
    let bytes = serde_json::to_vec(writer).expect("serialize the writer's message");
    serde_json::from_slice(&bytes).expect("deserialize with the other release")
}

fn round_trip<Current, Released>(original: &Released) -> Current
where
    Current: Serialize + DeserializeOwned,
    Released: Serialize + DeserializeOwned + PartialEq + Debug,
{
    let current: Current = exchange(original);
    let read_back: Released = exchange(&current);
    assert_eq!(&read_back, original);
    current
}

#[test]
fn desired_state_preserves_the_model_set_and_sealed_file() {
    let mut view: v031::DesiredState =
        serde_json::from_str(include_str!("golden/v0.28/desired-state.json")).unwrap();
    let machine = &mut view.instances[0];
    machine.model_set = Some(v031::ModelSetRef {
        version: "fixture-v1".into(),
        set_sha256: "a".repeat(64),
    });
    machine.recipe = Some(v031::RecipeSpec {
        id: "fixture".into(),
        sealed_file: Some(v031::SecretFile {
            path: "/etc/onv/fixture.env".into(),
            secret: "FIXTURE=example".into(),
        }),
        ..Default::default()
    });

    let current: now::DesiredState = round_trip(&view);
    let machine = &current.instances[0];
    assert_eq!(
        machine.model_set.as_ref().unwrap().set_sha256,
        "a".repeat(64)
    );
    let file = machine
        .recipe
        .as_ref()
        .unwrap()
        .sealed_file
        .as_ref()
        .unwrap();
    assert_eq!(file.path, "/etc/onv/fixture.env");
    assert_eq!(file.secret.expose(), "FIXTURE=example");
}

#[test]
fn inventory_preserves_the_model_set_and_its_distinct_image_digest() {
    let mut report: v031::InventoryReport =
        serde_json::from_str(include_str!("golden/v0.28/inventory.json")).unwrap();
    report.held_model_sets.push(v031::HeldModelSet {
        version: "fixture-v1".into(),
        set_sha256: "a".repeat(64),
        image_sha256: "b".repeat(64),
        node: Some("fixture-node".into()),
    });

    let current: now::InventoryReport = round_trip(&report);
    let held = &current.held_model_sets[0];
    assert_eq!(held.set_sha256, "a".repeat(64));
    assert_eq!(held.image_sha256, "b".repeat(64));
}

#[test]
fn control_messages_survive_a_mixed_release_exchange() {
    macro_rules! check {
        ($ty:ident, $fixture:literal) => {{
            let message: v031::$ty = serde_json::from_str(include_str!($fixture)).unwrap();
            round_trip::<now::$ty, _>(&message);
        }};
    }
    check!(Handshake, "golden/v0.28/handshake.json");
    check!(HandshakeAccepted, "golden/v0.28/handshake-accepted.json");
    check!(RefusalBody, "golden/v0.28/refusal.json");
    check!(Heartbeat, "golden/v0.28/heartbeat.json");
    check!(StatusReport, "golden/v0.28/status.json");
    check!(Leave, "golden/v0.27/leave.json");
    check!(ScrubWants, "golden/v0.27/scrubs-wants.json");
    check!(ScrubReport, "golden/v0.27/scrubs-report.json");
    check!(ScrubAnswer, "golden/v0.27/scrubs-answer.json");
    check!(ScrubGuestReport, "golden/v0.27/scrub-guest-report.json");
}

#[test]
fn released_consumers_recognize_lease_headers_and_secret_file_capability() {
    assert_eq!(now::HEADER_RUN_LEASE_OFFER, v031::HEADER_RUN_LEASE_OFFER);
    assert_eq!(now::HEADER_RUN_LEASE_ACK, v031::HEADER_RUN_LEASE_ACK);
    assert_eq!(now::CAPABILITY_SECRET_FILE, v031::CAPABILITY_SECRET_FILE);
}

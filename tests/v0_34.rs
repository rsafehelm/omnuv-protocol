//! Exercise both wire directions of v0.34.0's rank generation against the
//! independently compiled v0.33.0 release.
use omnuv_protocol as now;
use serde::{Serialize, de::DeserializeOwned};

fn exchange<T: DeserializeOwned>(writer: &impl Serialize) -> T {
    serde_json::from_slice(&serde_json::to_vec(writer).unwrap()).unwrap()
}

/// A released Core's view reads as no generation, and a released agent's
/// status as none applied; a new Core's generation and a new agent's read-back
/// travel, and each released side reads them with the field ignored.
#[test]
fn the_rank_generation_is_optional_both_ways() {
    let released: v033::DesiredState =
        serde_json::from_str(include_str!("golden/v0.28/desired-state.json")).unwrap();
    let mut view: now::DesiredState = exchange(&released);
    assert!(view.instances.iter().all(|i| i.rank_generation.is_none()), "a released Core's view named a generation");
    let i = view.instances.first_mut().expect("the golden view has a machine");
    i.rank_generation = Some(2);
    let wire = serde_json::to_value(&view).unwrap();
    assert_eq!(wire["instances"][0]["rank_generation"], 2);
    assert_eq!(exchange::<now::DesiredState>(&wire), view);
    assert_eq!(exchange::<v033::DesiredState>(&wire), released);

    let released: v033::StatusReport =
        serde_json::from_str(include_str!("golden/v0.28/status.json")).unwrap();
    let mut report: now::StatusReport = exchange(&released);
    assert!(report.instances.iter().all(|i| i.applied_rank_generation.is_none()), "a released agent said a generation");
    let i = report.instances.first_mut().expect("the golden report has a machine");
    i.applied_rank_generation = Some(2);
    let wire = serde_json::to_value(&report).unwrap();
    assert_eq!(wire["instances"][0]["applied_rank_generation"], 2);
    assert_eq!(exchange::<now::StatusReport>(&wire), report);
    assert_eq!(exchange::<v033::StatusReport>(&wire), released);
}

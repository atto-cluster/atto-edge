//! Contract model for edge: regional federation, locality-aware placement,
//! data residency and failover that respects residency.
//!
//! Models the design constraints in README.md: regional federation, data
//! residency, locality and edge activation. Residency is fail-closed: when
//! no allowed region can serve the data, the request fails rather than
//! leaking to a disallowed region.
use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq, Clone)]
struct Region {
    name: String,
    activated: bool, // edge activation: a region joins the federation
    alive: bool,
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum Placement {
    Local(String),        // placed in the preferred region
    Failover(String),     // preferred region down; an allowed region serves
    NotActivated,         // preferred region is not part of the federation
    ResidencyViolation,   // preferred region may not hold this data
    NoAllowedRegion,      // residency fail-closed: nothing allowed is up
}

/// A unit of data with an optional residency constraint: the set of regions
/// allowed to process it. `None` means unconstrained.
struct Data {
    residency: Option<BTreeSet<String>>,
}

fn place(data: &Data, regions: &[Region], preferred: &str) -> Placement {
    let pref = match regions.iter().find(|r| r.name == preferred) {
        Some(r) => r,
        None => return Placement::NotActivated, // unknown region: never activated
    };
    if !pref.activated {
        return Placement::NotActivated;
    }
    let allowed = |name: &str| match &data.residency {
        None => true,
        Some(set) => set.contains(name),
    };
    if !allowed(&pref.name) {
        // Residency says the preferred region may not hold this data.
        return Placement::ResidencyViolation;
    }
    if pref.alive {
        return Placement::Local(pref.name.clone());
    }
    // Failover: only into regions that are activated, alive and allowed.
    match regions.iter().find(|r| r.activated && r.alive && allowed(&r.name)) {
        Some(r) => Placement::Failover(r.name.clone()),
        None => Placement::NoAllowedRegion,
    }
}

fn region(name: &str, activated: bool, alive: bool) -> Region {
    Region { name: name.into(), activated, alive }
}

#[test]
fn locality_places_in_the_preferred_activated_region() {
    let regions = vec![region("eu", true, true), region("us", true, true)];
    let data = Data { residency: None };
    assert_eq!(place(&data, &regions, "eu"), Placement::Local("eu".into()));
    assert_eq!(place(&data, &regions, "us"), Placement::Local("us".into()));
    // An unknown region was never activated.
    assert_eq!(place(&data, &regions, "ap"), Placement::NotActivated);
    // A known region that has not joined the federation refuses placement.
    let regions = vec![region("eu", true, true), region("ap", false, true)];
    assert_eq!(place(&data, &regions, "ap"), Placement::NotActivated);
}

#[test]
fn residency_is_fail_closed() {
    let regions = vec![region("eu", true, true), region("us", true, true)];
    let eu_only = Data { residency: Some(["eu".to_string()].into_iter().collect()) };
    // Preferred region may not hold the data: violation, no silent leak.
    assert_eq!(place(&eu_only, &regions, "us"), Placement::ResidencyViolation);
    // Unconstrained data may go anywhere.
    let open = Data { residency: None };
    assert_eq!(place(&open, &regions, "us"), Placement::Local("us".into()));
}

#[test]
fn failover_respects_residency_and_activation() {
    let eu_only = Data { residency: Some(["eu".to_string()].into_iter().collect()) };
    let regions = vec![region("eu", true, false), region("us", true, true)];
    // eu down: fail over to us even though residency names eu — us is
    // allowed? No: residency names only eu, and us is not in the set.
    assert_eq!(place(&eu_only, &regions, "eu"), Placement::NoAllowedRegion);

    let eu_and_us = Data { residency: Some(["eu".to_string(), "us".to_string()].into_iter().collect()) };
    let regions = vec![region("eu", true, false), region("us", true, true), region("ap", true, true)];
    assert_eq!(place(&eu_and_us, &regions, "eu"), Placement::Failover("us".into()));
    // A disallowed region that is up is skipped even before an allowed one.
    let regions = vec![region("eu", true, false), region("ap", false, true), region("us", true, true)];
    assert_eq!(place(&eu_and_us, &regions, "eu"), Placement::Failover("us".into()));
}
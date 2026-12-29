//! Residency filter followed by region preference and weighted ActorGroup selection.
use atto_ensemble::{choose, Member};
pub fn route<'a>(
    members: &'a [Member],
    allowed: &[u32],
    local: u32,
    generation: u64,
    key: u64,
) -> Option<&'a Member> {
    let eligible = members.iter().filter(|m| allowed.contains(&m.region));
    choose(
        eligible.clone().filter(|m| m.region == local),
        key,
        generation,
    )
    .or_else(|| choose(eligible, key, generation))
}
#[test]
fn fail_closed() {
    let a = Member {
        id: 1,
        region: 7,
        generation: 1,
        weight: 1,
        available: 1,
        healthy: true,
        draining: false,
    };
    let b = Member {
        id: 2,
        region: 8,
        ..a
    };
    assert_eq!(route(&[a, b], &[7, 8], 7, 1, 9).unwrap().id, 1);
    assert!(route(&[a, b], &[], 7, 1, 9).is_none());
    let down = Member {
        healthy: false,
        ..a
    };
    assert!(route(&[down, b], &[7], 7, 1, 9).is_none());
    assert_eq!(route(&[down, b], &[7, 8], 7, 1, 9).unwrap().id, 2);
}

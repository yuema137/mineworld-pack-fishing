//! Fishing over a hand-built lake, through presence's real `observe` and the kernel's real dispatch and
//! clock: offered complete to whoever may fish; refused with the reason a client can act on, writing
//! nothing; a catch that comes into the angler's holdings through inventory's own fact, caused by the
//! request; and no catch for an angler who walked away.

mod support;

use acme_fishing::{Angler, Fish, FishingEnded, FishingStarted};
use mineworld_contracts::{ActionResult, Causation, Event, EventEnvelope, Rejection};
use mineworld_inventory::ItemsProduced;
use support::{CATCH, GENESIS, Lake, fishing, t};

fn of_type<E: Event>(facts: &[EventEnvelope]) -> Vec<&EventEnvelope> {
    facts
        .iter()
        .filter(|fact| *fact.event_type() == E::EVENT_TYPE)
        .collect()
}

fn ended(fact: &EventEnvelope) -> FishingEnded {
    serde_json::from_slice(fact.payload().payload_for::<FishingEnded>().expect("ours"))
        .expect("decodes")
}

#[test]
fn a_person_at_the_spot_who_can_carry_one_more_is_offered_one_complete_fish() {
    let lake = Lake::begun(true);
    let seen = lake.observation("alice", GENESIS);
    let offered = fishing(&seen);
    assert_eq!(offered.len(), 1, "alice, at the lake, is offered fish once");
    assert!(offered[0].target().is_none());
    assert!(offered[0].is_available());
    let payload = offered[0].payload().expect("complete").clone();
    assert_eq!(
        serde_json::from_value::<Fish>(payload).expect("a fish"),
        Fish {}
    );
    for (who, why) in [
        ("bob", "the café is not a fishing spot"),
        ("carol", "carol cannot carry one more"),
    ] {
        assert!(
            fishing(&lake.observation(who, GENESIS)).is_empty(),
            "{who}: {why}"
        );
    }
}

#[test]
fn an_accepted_fish_starts_a_catch_that_produces_one_into_holdings_when_due() {
    let mut lake = Lake::begun(true);
    let started = lake.fish("alice", None, t(1));
    assert!(
        matches!(started.result(), ActionResult::Accepted { .. }),
        "{:?}",
        started.result()
    );
    let facts = started.events();
    assert_eq!(facts.len(), 1, "fishing-started, and nothing else yet");
    assert_eq!(*facts[0].event_type(), FishingStarted::EVENT_TYPE);
    assert!(matches!(facts[0].caused_by(), Causation::Action(_)));
    assert!(
        lake.world
            .read()
            .component::<Angler>(lake.id("alice"))
            .is_some(),
        "alice is an angler"
    );
    assert!(
        fishing(&lake.observation("alice", t(2))).is_empty(),
        "an angler is not offered fish again"
    );

    let early = lake
        .world
        .advance_to(t(CATCH))
        .expect("advance")
        .into_events();
    assert!(of_type::<ItemsProduced>(&early).is_empty(), "not due yet");

    let due = lake
        .world
        .advance_to(t(1 + CATCH))
        .expect("advance")
        .into_events();
    let produced = of_type::<ItemsProduced>(&due);
    let ends = of_type::<FishingEnded>(&due);
    assert_eq!((produced.len(), ends.len()), (1, 1), "{due:#?}");
    assert_eq!(produced[0].participants(), &[lake.id("alice")]);
    assert!(
        matches!(produced[0].caused_by(), Causation::Process(_)),
        "the catch process caused it: {:?}",
        produced[0].caused_by()
    );
    assert!(ended(ends[0]).caught());
    assert_eq!(
        lake.holds("alice", "fish"),
        1,
        "one fish into alice's holdings"
    );
    assert!(
        lake.world
            .read()
            .component::<Angler>(lake.id("alice"))
            .is_none(),
        "the angler is cleared"
    );
    assert_eq!(
        fishing(&lake.observation("alice", t(2 + CATCH))).len(),
        1,
        "and may fish again"
    );
}

#[test]
fn each_refusal_names_its_reason_and_writes_nothing() {
    let mut lake = Lake::begun(true);
    let first = lake.fish("alice", None, t(1));
    assert!(matches!(first.result(), ActionResult::Accepted { .. }));
    let cases = [
        ("bob", None, Rejection::TooFarAway, "the café is not a spot"),
        ("alice", None, Rejection::Busy, "alice is already fishing"),
        (
            "carol",
            None,
            Rejection::PreconditionFailed,
            "carol cannot carry one more",
        ),
        (
            "carol",
            Some("bob"),
            Rejection::NoSupportedInteraction,
            "fishing has no target",
        ),
        (
            "lake",
            None,
            Rejection::NoSupportedInteraction,
            "a place does not fish",
        ),
    ];
    for (who, target, expected, why) in cases {
        let before = lake.state();
        let done = lake.fish(who, target, t(2));
        assert_eq!(*done.result(), ActionResult::Rejected(expected), "{why}");
        assert!(done.events().is_empty(), "{why}");
        assert_eq!(lake.state(), before, "{why}: nothing written");
    }
}

#[test]
fn an_angler_who_walks_away_catches_nothing_and_is_cleared() {
    let mut lake = Lake::begun(true);
    assert!(matches!(
        lake.fish("alice", None, t(1)).result(),
        ActionResult::Accepted { .. }
    ));
    let walked = lake.walk("alice", "cafe", t(2));
    assert!(
        matches!(walked.result(), ActionResult::Accepted { .. }),
        "{:?}",
        walked.result()
    );
    let due = lake
        .world
        .advance_to(t(1 + CATCH))
        .expect("advance")
        .into_events();
    assert!(
        of_type::<ItemsProduced>(&due).is_empty(),
        "no catch away from the spot"
    );
    let ends = of_type::<FishingEnded>(&due);
    assert_eq!(ends.len(), 1);
    assert!(!ended(ends[0]).caught());
    assert_eq!(lake.holds("alice", "fish"), 0);
    assert!(
        lake.world
            .read()
            .component::<Angler>(lake.id("alice"))
            .is_none()
    );
}

#[test]
fn a_spot_outside_thirty_to_two_hundred_and_forty_minutes_is_refused_as_written() {
    for minutes in [29, 241, 0] {
        let section = format!("{{ catch: fish, minutes: {minutes} }}");
        let refused =
            serde_saphyr::from_str::<acme_fishing::AuthoredSpot>(&section).expect_err("refused");
        assert!(
            refused.to_string().contains("30 to 240 minutes"),
            "{minutes}: {refused}"
        );
    }
    assert!(
        serde_saphyr::from_str::<acme_fishing::AuthoredSpot>(
            "{ catch: fish, minutes: 60, bait: worm }"
        )
        .is_err(),
        "an unknown field is refused"
    );
}

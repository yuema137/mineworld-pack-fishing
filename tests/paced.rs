//! Fishing through MineWorld's unchanged paced controller, which was never compiled against this pack
//! (`ARC-34`): `fish` is a complete affordance, so the controller attempts it like any other.
//!
//! The lake is driven as `mineworld run` drives a World Pack: seat *k* is consulted at
//! `genesis + k + m·P`, with P = 900 s.
//!
//! Criterion, stated before running: over 5 days at least one fish is requested and accepted, at least
//! one catch comes into somebody's holdings as inventory's `items-produced` caused by a catch process
//! that a `fish` request started; every request the controller made was accepted; two runs of one seed
//! are byte-identical.

mod support;

use acme_fishing::FishingStarted;
use mineworld_contracts::{
    ActionId, ActionIntent, ActionResult, Causation, EntityId, Event, EventEnvelope, SimDuration,
    WorldTime,
};
use mineworld_inventory::ItemsProduced;
use mineworld_presence::observe;
use mineworld_rule_controller::PacedRuleController;
use support::{Lake, providers};

const PACE: i64 = 900;
const DAY: i64 = 86_400;
const DAYS: i64 = 5;
const SEED: u64 = 7;

struct Run {
    facts: Vec<u8>,
    fished: Vec<(ActionId, bool)>,
    recorded: Vec<EventEnvelope>,
}

fn run() -> Run {
    let mut lake = Lake::begun(true);
    let mut facts = Vec::new();
    let mut recorded = lake.genesis.clone();
    let seats: Vec<EntityId> = ["alice", "bob", "carol"]
        .iter()
        .map(|name| lake.id(name))
        .collect();
    let controller = PacedRuleController::new(SEED, SimDuration::from_seconds(PACE));
    let providers = providers();
    let mut next_action = 1;
    let mut fished = Vec::new();
    'rounds: for round in 0.. {
        for (k, seat) in seats.iter().enumerate() {
            let at = i64::try_from(k).expect("small") + round * PACE;
            if at >= DAYS * DAY {
                break 'rounds;
            }
            let now = WorldTime::from_seconds(at);
            let mut step = lake.world.advance_to(now).expect("advance").into_events();
            let seen = observe(&lake.world, *seat, now, &providers);
            if let Some(request) = controller.decide(&seen) {
                let is_fish = request.action_type().as_str() == "fish";
                let id = ActionId::from_raw(next_action);
                next_action += 1;
                let intent = ActionIntent::allocate(request, id, now);
                let dispatched = lake.world.dispatch(&intent, now).expect("dispatch answers");
                if is_fish {
                    let accepted = matches!(dispatched.result(), ActionResult::Accepted { .. });
                    fished.push((id, accepted));
                }
                step.extend(dispatched.events().iter().cloned());
            }
            for fact in step {
                facts.extend(serde_json::to_vec(&fact).expect("encodes"));
                facts.push(b'\n');
                recorded.push(fact);
            }
        }
    }
    Run {
        facts,
        fished,
        recorded,
    }
}

#[test]
fn the_unchanged_paced_controller_fishes_and_a_catch_comes_into_holdings() {
    let run = run();
    println!("{} fish requests", run.fished.len());
    assert!(
        !run.fished.is_empty(),
        "the controller fished at least once"
    );
    assert!(
        run.fished.iter().all(|(_, accepted)| *accepted),
        "every fish the controller asked for was offered complete, and accepted"
    );
    // Located: the catch processes that a fish request started, by the fishing-started each request
    // caused; then counted: items-produced caused by one of those processes.
    let requested: Vec<ActionId> = run.fished.iter().map(|(id, _)| *id).collect();
    let started: Vec<&EventEnvelope> = run
        .recorded
        .iter()
        .filter(|fact| *fact.event_type() == FishingStarted::EVENT_TYPE)
        .filter(|fact| matches!(fact.caused_by(), Causation::Action(id) if requested.contains(id)))
        .collect();
    assert_eq!(
        started.len(),
        requested.len(),
        "one fishing-started per request"
    );
    let catches = run
        .recorded
        .iter()
        .filter(|fact| *fact.event_type() == ItemsProduced::EVENT_TYPE)
        .filter(|fact| matches!(fact.caused_by(), Causation::Process(_)))
        .count();
    println!("{catches} catches");
    assert!(catches >= 1, "at least one catch came into holdings");
}

#[test]
fn two_runs_of_one_seed_are_byte_identical() {
    let (first, second) = (run(), run());
    assert!(
        !first.fished.is_empty(),
        "the comparison is of runs that fished"
    );
    assert!(first.facts == second.facts, "the two runs' facts differ");
}

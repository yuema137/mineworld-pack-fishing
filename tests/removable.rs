//! The pack removed (MineWorld's `AC-2`, `INV-10`): a world that does not enable fishing offers `fish`
//! nowhere, answers it `Unavailable`, and nothing changes; fishing without inventory is refused by the
//! registry, naming inventory.

mod support;

use acme_fishing::FishingSystem;
use mineworld_contracts::ActionResult;
use mineworld_inventory::InventorySystem;
use mineworld_kernel::{KernelError, SystemIdentity, World};
use mineworld_presence::PresenceSystem;
use support::{GENESIS, Lake, fishing, t};

/// The only switch for the "without" world. Set to `true`, that world enables fishing after all — the
/// negative control that shows the assertions below can fail.
const WITHOUT: bool = false;

#[test]
fn a_world_without_fishing_offers_no_fish_answers_unavailable_and_holds_still() {
    let mut lake = Lake::begun(WITHOUT);
    for observer in ["alice", "bob", "carol"] {
        assert!(
            fishing(&lake.observation(observer, GENESIS)).is_empty(),
            "{observer} is offered fish in a world without fishing"
        );
    }
    let before = lake.state();
    let done = lake.fish("alice", None, t(1));
    assert_eq!(*done.result(), ActionResult::Unavailable);
    assert!(done.events().is_empty());
    let later = lake
        .world
        .advance_to(t(86_400))
        .expect("advance")
        .into_events();
    assert!(later.is_empty(), "nothing happens: {later:?}");
    assert_eq!(lake.state(), before, "no state changes");
}

#[test]
fn fishing_without_inventory_is_refused_naming_inventory() {
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence");
    match world.install(FishingSystem) {
        Err(KernelError::SystemDependencyMissing { system, dependency }) => {
            assert_eq!(system, FishingSystem::ID);
            assert_eq!(dependency, InventorySystem::ID);
        }
        other => panic!("the registry must refuse, naming inventory: {other:?}"),
    }
}

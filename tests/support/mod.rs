//! A lake beside a café, composed from MineWorld's real packs — presence, movement, item, inventory —
//! and, unless a test leaves it out, this pack. Kinds, holdings and the lake's `fishing:` section are
//! seeded through the section contract exactly as MineWorld's World Pack loader seeds them.
//!
//! ```text
//! lake    a fishing spot: catch fish, 60 minutes      ─┐ one passage, no positions (a semantic
//! cafe    not a spot                                  ─┘ world: moving through it is one `move`)
//! fish    food        mug    goods
//! alice   at the lake, carries nothing
//! bob     at the café, carries nothing
//! carol   at the lake, carries six mugs: she cannot carry one more
//! ```

#![allow(dead_code)]

use std::collections::BTreeMap;

use acme_fishing::{Fish, FishingSystem};
use mineworld_authoring::{AuthoredSection, Seeding};
use mineworld_contracts::{
    ActionId, ActionIntent, ActionRecord, Affordance, EntityId, EntityKey, EntityType,
    EventEnvelope, ItemId, Location, Observation, PersonId, PlaceId, WorldTime,
};
use mineworld_inventory::{AuthoredHoldings, Holdings, InventorySystem};
use mineworld_item::{AuthoredItem, ItemSystem};
use mineworld_kernel::{Dispatched, Emission, World};
use mineworld_movement::{Move, MovementSystem, passage};
use mineworld_presence::{PerceptionProvider, PresenceSystem, arrival};
use serde_json::Value;

pub const GENESIS: WorldTime = WorldTime::from_seconds(0);

/// The lake's catch takes this many seconds.
pub const CATCH: i64 = 60 * 60;

pub fn key(name: &str) -> EntityKey {
    EntityKey::new(name).expect("a key")
}

pub fn t(seconds: i64) -> WorldTime {
    WorldTime::from_seconds(seconds)
}

/// Every provider a run consults, fishing included whether or not the world installed it.
pub fn providers() -> [&'static dyn PerceptionProvider; 5] {
    [
        &PresenceSystem,
        &MovementSystem,
        &ItemSystem,
        &InventorySystem,
        &FishingSystem,
    ]
}

pub struct Lake {
    pub world: World,
    pub keys: BTreeMap<EntityKey, EntityId>,
    pub genesis: Vec<EventEnvelope>,
    next_action: u64,
}

impl Lake {
    /// The lake, begun at [`GENESIS`], with this pack installed or not.
    pub fn begun(with_fishing: bool) -> Self {
        Self::begun_with(with_fishing, "{ catch: fish, minutes: 60 }")
    }

    /// The lake, its `fishing:` section as written.
    pub fn begun_with(with_fishing: bool, section: &str) -> Self {
        let mut world = World::new();
        world.install(PresenceSystem).expect("presence");
        world.install(MovementSystem).expect("movement");
        world.install(ItemSystem).expect("item");
        world.install(InventorySystem).expect("inventory");
        if with_fishing {
            world
                .install(FishingSystem)
                .expect("fishing installs after presence and inventory");
        }
        let mut keys = BTreeMap::new();
        for (name, entity_type) in [
            ("lake", EntityType::Place),
            ("cafe", EntityType::Place),
            ("alice", EntityType::Person),
            ("bob", EntityType::Person),
            ("carol", EntityType::Person),
            ("fish", EntityType::Item),
            ("mug", EntityType::Item),
        ] {
            let id = world
                .create_entity(key(name), entity_type)
                .expect("created");
            keys.insert(key(name), id);
        }
        let place =
            |name: &str| PlaceId::new(keys[&key(name)], EntityType::Place).expect("a place");
        let (lake, cafe) = (place("lake"), place("cafe"));
        let mut facts: Vec<Emission> = vec![passage(lake, None, cafe, None)];
        for (person, at) in [("alice", lake), ("bob", cafe), ("carol", lake)] {
            let person = PersonId::new(keys[&key(person)], EntityType::Person).expect("a person");
            facts.push(arrival(&world.read(), person, Location::in_place(at)).expect("admitted"));
        }
        {
            let read = world.read();
            let seeding = Seeding::new(&read, &keys);
            for (item, category) in [("fish", "food"), ("mug", "goods")] {
                let authored: AuthoredItem =
                    serde_saphyr::from_str(&format!("category: {category}")).expect("a section");
                facts.extend(
                    ItemSystem::seed(&seeding, keys[&key(item)], &authored).expect("seeded"),
                );
            }
            let held: AuthoredHoldings = serde_saphyr::from_str("{ mug: 6 }").expect("a section");
            facts.extend(
                InventorySystem::seed(&seeding, keys[&key("carol")], &held).expect("seeded"),
            );
            if with_fishing {
                let spot = serde_saphyr::from_str(section).expect("a fishing section");
                facts.extend(
                    FishingSystem::seed(&seeding, keys[&key("lake")], &spot).expect("seeded"),
                );
            }
        }
        let genesis = world.genesis(GENESIS, facts).expect("begins");
        Self {
            world,
            keys,
            genesis,
            next_action: 1,
        }
    }

    pub fn id(&self, name: &str) -> EntityId {
        self.keys[&key(name)]
    }

    pub fn item(&self, name: &str) -> ItemId {
        ItemId::new(self.id(name), EntityType::Item).expect("an item")
    }

    pub fn place(&self, name: &str) -> PlaceId {
        PlaceId::new(self.id(name), EntityType::Place).expect("a place")
    }

    pub fn observation(&self, observer: &str, at: WorldTime) -> Observation<Value> {
        mineworld_presence::observe(&self.world, self.id(observer), at, &providers())
    }

    /// How many of `item` `holder` carries.
    pub fn holds(&self, holder: &str, item: &str) -> u32 {
        self.world
            .read()
            .component::<Holdings>(self.id(holder))
            .map_or(0, |held| held.count(self.item(item)))
    }

    fn dispatch(
        &mut self,
        actor: EntityId,
        record: ActionRecord,
        target: Option<EntityId>,
        at: WorldTime,
    ) -> Dispatched {
        let id = ActionId::from_raw(self.next_action);
        self.next_action += 1;
        let mut intent = ActionIntent::new(id, actor, record, at);
        if let Some(target) = target {
            intent = intent.with_target(target);
        }
        self.world.dispatch(&intent, at).expect("dispatch answers")
    }

    /// `who` asks to fish at `at`, perhaps at `target`.
    pub fn fish(&mut self, who: &str, target: Option<&str>, at: WorldTime) -> Dispatched {
        let actor = self.id(who);
        let target = target.map(|name| self.id(name));
        let record = ActionRecord::new::<Fish>(serde_json::to_vec(&Fish {}).expect("encodes"));
        self.dispatch(actor, record, target, at)
    }

    /// `who` walks to `place` at `at`.
    pub fn walk(&mut self, who: &str, place: &str, at: WorldTime) -> Dispatched {
        let actor = self.id(who);
        let to = Location::in_place(self.place(place));
        let record =
            ActionRecord::new::<Move>(serde_json::to_vec(&Move::new(to)).expect("encodes"));
        self.dispatch(actor, record, None, at)
    }

    /// Every component and relation, as bytes: "writes nothing" is compared on these.
    pub fn state(&self) -> Vec<u8> {
        let snapshot = self.world.snapshot().expect("a snapshot");
        serde_json::to_vec(&(&snapshot.components, &snapshot.relations)).expect("encodes")
    }
}

/// The `fish` affordances of an observation.
pub fn fishing(observation: &Observation<Value>) -> Vec<&Affordance<Value>> {
    observation
        .affordances()
        .iter()
        .filter(|affordance| affordance.action_type().as_str() == "fish")
        .collect()
}

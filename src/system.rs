//! The installable system: what it declares, how it decides a request, the facts it reduces, and the
//! wake that ends a catch.

use mineworld_contracts::{
    ActionIntent, EntityId, Event, EventEnvelope, EventTypeId, PersonId, PlaceId, Rejection,
    SystemId, Visibility, WorldTime,
};
use mineworld_inventory::{InventorySystem, ItemsProduced};
use mineworld_kernel::{
    Declarations, Emission, KernelError, Process, ProcessStart, System, SystemDeclaration,
    SystemIdentity, SystemVersion, WorldRead, WorldView,
};
use mineworld_presence::{Offer, PerceptionProvider, Presence, PresenceSystem};
use mineworld_sdk::SystemPack;

use crate::action::Fish;
use crate::codec;
use crate::component::{Angler, FishingSpot};
use crate::event::{FishingEnded, FishingSpotted, FishingStarted};
use crate::offer::{admit, offers};
use crate::process::{Catch, CatchState};

/// Which of this pack's facts belong in a person's biography: a fishing trip's end, caught or not.
pub const BIOGRAPHICAL: &[EventTypeId] = &[FishingEnded::EVENT_TYPE];

/// Seconds in a minute.
const MINUTE: i64 = 60;

/// Fishing at a place that has water.
#[derive(Default)]
pub struct FishingSystem;

impl SystemIdentity for FishingSystem {
    const ID: SystemId = SystemId::from_static("fishing");
}

/// What a MineWorld build needs to know about this pack beyond [`System`]: its identity, its
/// biographical fact, and the `fishing:` section of a place's file (`src/section.rs`). It takes no
/// world-level configuration.
impl SystemPack for FishingSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    const BIOGRAPHICAL: &'static [EventTypeId] = BIOGRAPHICAL;
    mineworld_sdk::owns_section!();
}

impl System for FishingSystem {
    const VERSION: SystemVersion = SystemVersion::new(1);

    /// Depends on presence, whose positions it reads, and on inventory, whose `items-produced` it
    /// states through inventory's checked constructor.
    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([PresenceSystem::ID, InventorySystem::ID])
            .owning::<FishingSpot>()
            .owning::<Angler>()
            .providing::<Fish>()
            .emitting::<FishingSpotted>()
            .emitting::<FishingStarted>()
            .emitting::<FishingEnded>()
            .emitting::<ItemsProduced>()
            .subscribing_to::<FishingSpotted>()
            .subscribing_to::<FishingStarted>()
            .subscribing_to::<FishingEnded>()
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        tables.component::<FishingSpot>()?;
        tables.component::<Angler>()
    }

    /// Whether this request may begin a catch: see [`admit`] for the order of refusals.
    fn validate(&self, world: &WorldRead<'_>, intent: &ActionIntent) -> Result<(), Rejection> {
        codec::read_fish(intent)?;
        admit(world, intent.actor(), intent.target()).map(|_| ())
    }

    /// `fishing-started`, due after the spot's minutes. Its reduction starts the catch.
    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let refused = |reason| KernelError::FactRefusedByOwner {
            system: Self::ID,
            event_type: FishingStarted::EVENT_TYPE,
            reason,
        };
        codec::read_fish(intent).map_err(refused)?;
        let (angler, place, spot) =
            admit(&world.read(), intent.actor(), intent.target()).map_err(refused)?;
        let due =
            WorldTime::from_seconds(world.at().seconds() + i64::from(spot.minutes()) * MINUTE);
        Ok(vec![started(angler, place, due)])
    }

    /// `fishing-spot` → the place's [`FishingSpot`]; `fishing-started` → the [`Angler`] and its catch
    /// process; `fishing-ended` → the Angler cleared. The only writes of this pack's state.
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        let kind = event.event_type();
        if *kind == FishingSpotted::EVENT_TYPE {
            let spotted: FishingSpotted = codec::event_payload(event.payload())?;
            world.insert(
                spotted.place().entity_id(),
                FishingSpot::new(spotted.catch(), spotted.minutes()),
            )?;
        } else if *kind == FishingStarted::EVENT_TYPE {
            let started: FishingStarted = codec::event_payload(event.payload())?;
            let angler = started.angler().entity_id();
            world.start_process(
                ProcessStart::<Catch>::new(codec::encode(&CatchState::new(
                    started.angler(),
                    started.place(),
                )))
                .with_participants(vec![angler])
                .at_place(started.place())
                .ending_at(started.due())
                .uninterruptible(),
            )?;
            world.insert(angler, Angler::new(started.place(), started.due()))?;
        } else if *kind == FishingEnded::EVENT_TYPE {
            let ended: FishingEnded = codec::event_payload(event.payload())?;
            world.remove::<Angler>(ended.angler().entity_id())?;
        }
        Ok(Vec::new())
    }

    /// The catch is due: one of the spot's kind into the angler's holdings if they are still there
    /// and can carry it, through inventory's `produce`; `fishing-ended` either way; the process ends.
    fn wake(
        &self,
        world: &mut WorldView<'_, Self>,
        process: &Process,
    ) -> Result<Vec<Emission>, KernelError> {
        let state: CatchState =
            codec::state(process.state_for::<Catch>()?).ok_or(KernelError::ProcessNotRunning {
                process: process.id(),
            })?;
        let angler = state.angler().entity_id();
        let produced = caught(&world.read(), angler, state.place());
        world.end_process::<Catch>(process.id())?;
        let mut out = Vec::new();
        let caught = produced.is_some();
        out.extend(produced);
        out.push(ended(state.angler(), state.place(), caught));
        Ok(out)
    }
}

/// Inventory's `items-produced` for one of the spot's catch, when `angler` is still at `place` and
/// inventory admits it; [`None`] otherwise.
fn caught(world: &WorldRead<'_>, angler: EntityId, place: PlaceId) -> Option<Emission> {
    let here = world
        .component::<Presence>(angler)
        .is_some_and(|presence| presence.location().place() == place);
    if !here {
        return None;
    }
    let spot = world.component::<FishingSpot>(place.entity_id())?;
    mineworld_inventory::produce(world, angler, spot.catch(), 1).ok()
}

/// `fishing-started`, visible to the angler.
fn started(angler: PersonId, place: PlaceId, due: WorldTime) -> Emission {
    let who = angler.entity_id();
    Emission::new::<FishingStarted>(
        codec::encode(&FishingStarted::new(angler, place, due)),
        Visibility::Entities([who].into_iter().collect()),
    )
    .about(vec![who])
    .with_participants(vec![who])
    .at_place(place)
}

/// `fishing-ended`, visible to the angler.
fn ended(angler: PersonId, place: PlaceId, caught: bool) -> Emission {
    let who = angler.entity_id();
    Emission::new::<FishingEnded>(
        codec::encode(&FishingEnded::new(angler, place, caught)),
        Visibility::Entities([who].into_iter().collect()),
    )
    .about(vec![who])
    .with_participants(vec![who])
    .at_place(place)
}

impl PerceptionProvider for FishingSystem {
    /// One complete `fish` to a living person at a spot who is not fishing and can carry one more.
    /// Discloses nothing: the offer is this pack's only appearance in an observation.
    fn offers(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        target: Option<EntityId>,
    ) -> Vec<Offer> {
        offers(world, observer, target)
    }
}

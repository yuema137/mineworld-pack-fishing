//! The facts this pack records, each reduced by this pack alone. None has a public constructor.

use mineworld_contracts::{
    Event, EventSchemaVersion, EventTypeId, ItemId, PersonId, PlaceId, SystemId, WorldTime,
};
use mineworld_kernel::SystemIdentity;
use serde::{Deserialize, Serialize};

use crate::system::FishingSystem;

/// `place` is a fishing spot where `catch` is caught in `minutes`: a genesis fact from the place's
/// `fishing:` section. `SystemInternal`: what a place affords is offered, not disclosed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FishingSpotted {
    place: PlaceId,
    catch: ItemId,
    minutes: u32,
}

impl Event for FishingSpotted {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("fishing-spot");
    const OWNER: SystemId = FishingSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl FishingSpotted {
    pub(crate) const fn new(place: PlaceId, catch: ItemId, minutes: u32) -> Self {
        Self {
            place,
            catch,
            minutes,
        }
    }

    /// The spot.
    pub const fn place(&self) -> PlaceId {
        self.place
    }

    /// The kind caught there.
    pub const fn catch(&self) -> ItemId {
        self.catch
    }

    /// How long a catch takes.
    pub const fn minutes(&self) -> u32 {
        self.minutes
    }
}

/// `angler` began fishing at `place`; the catch is due at `due`. Visible to the angler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FishingStarted {
    angler: PersonId,
    place: PlaceId,
    due: WorldTime,
}

impl Event for FishingStarted {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("fishing-started");
    const OWNER: SystemId = FishingSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl FishingStarted {
    pub(crate) const fn new(angler: PersonId, place: PlaceId, due: WorldTime) -> Self {
        Self { angler, place, due }
    }

    /// Who.
    pub const fn angler(&self) -> PersonId {
        self.angler
    }

    /// Where.
    pub const fn place(&self) -> PlaceId {
        self.place
    }

    /// When the catch is due.
    pub const fn due(&self) -> WorldTime {
        self.due
    }
}

/// `angler`'s fishing at `place` ended; `caught` says whether a catch came into their holdings.
/// Biographical. Visible to the angler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FishingEnded {
    angler: PersonId,
    place: PlaceId,
    caught: bool,
}

impl Event for FishingEnded {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("fishing-ended");
    const OWNER: SystemId = FishingSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl FishingEnded {
    pub(crate) const fn new(angler: PersonId, place: PlaceId, caught: bool) -> Self {
        Self {
            angler,
            place,
            caught,
        }
    }

    /// Who.
    pub const fn angler(&self) -> PersonId {
        self.angler
    }

    /// Where.
    pub const fn place(&self) -> PlaceId {
        self.place
    }

    /// Whether the catch came into their holdings.
    pub const fn caught(&self) -> bool {
        self.caught
    }
}

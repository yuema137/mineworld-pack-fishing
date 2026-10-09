//! The state this pack owns: which places are fishing spots, and who is fishing.

use mineworld_contracts::{ItemId, PlaceId, WorldTime};
use mineworld_kernel::owned_component;
use serde::{Deserialize, Serialize};

use crate::system::FishingSystem;

/// A place one can fish at: what is caught there, and how long a catch takes.
///
/// Written only by this pack, reducing its `fishing-spot` genesis fact, so a replay rebuilds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FishingSpot {
    catch: ItemId,
    minutes: u32,
}

owned_component! {
    component = FishingSpot,
    owner = FishingSystem,
    component_type = "fishing-spot",
    schema_version = 1,
}

impl FishingSpot {
    pub(crate) const fn new(catch: ItemId, minutes: u32) -> Self {
        Self { catch, minutes }
    }

    /// The kind a catch here is.
    pub const fn catch(&self) -> ItemId {
        self.catch
    }

    /// How many minutes a catch takes; within `30..=240`.
    pub const fn minutes(&self) -> u32 {
        self.minutes
    }
}

/// A person who is fishing: where, and when the catch is due.
///
/// Written when this pack reduces its `fishing-started`, cleared when it reduces `fishing-ended`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Angler {
    place: PlaceId,
    due: WorldTime,
}

owned_component! {
    component = Angler,
    owner = FishingSystem,
    component_type = "angler",
    schema_version = 1,
}

impl Angler {
    pub(crate) const fn new(place: PlaceId, due: WorldTime) -> Self {
        Self { place, due }
    }

    /// The spot.
    pub const fn place(&self) -> PlaceId {
        self.place
    }

    /// When the catch is due.
    pub const fn due(&self) -> WorldTime {
        self.due
    }
}

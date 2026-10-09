//! A catch as a Process: started when somebody begins fishing, woken once when it is due, then ended.

use mineworld_contracts::{PersonId, PlaceId, ProcessTypeId};
use mineworld_kernel::ProcessKind;
use serde::{Deserialize, Serialize};

use crate::system::FishingSystem;

/// The kind of process a catch is, owned — as a type — by [`FishingSystem`], so no other system can
/// reschedule or end one.
pub struct Catch;

impl ProcessKind for Catch {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("catch");
    type Owner = FishingSystem;
}

/// This pack's state for one catch: who is fishing, and where.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatchState {
    angler: PersonId,
    place: PlaceId,
}

impl CatchState {
    pub(crate) const fn new(angler: PersonId, place: PlaceId) -> Self {
        Self { angler, place }
    }

    /// Who.
    pub const fn angler(&self) -> PersonId {
        self.angler
    }

    /// Where.
    pub const fn place(&self) -> PlaceId {
        self.place
    }
}

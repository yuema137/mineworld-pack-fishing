//! The action this pack provides: fish.

use mineworld_contracts::{Action, ActionTypeId, SystemId};
use mineworld_kernel::SystemIdentity;
use serde::{Deserialize, Serialize};

use crate::system::FishingSystem;

/// Fish where one stands. No fields: the spot is wherever the angler is, and the catch is the spot's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fish {}

impl Action for Fish {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("fish");
    const OWNER: SystemId = FishingSystem::ID;
}

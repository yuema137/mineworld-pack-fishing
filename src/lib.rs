//! Fishing, as a MineWorld **System Pack** written outside the MineWorld repository.
//!
//! It depends on the framework only through its published surface — `mineworld-sdk`, `-kernel`,
//! `-contracts`, `-authoring`, `-presence` and `-inventory`, each by version — and is installed into a
//! MineWorld build by two lines pinned to a commit of this repository (MineWorld's `MODULE_SPEC.md`
//! §3.2, `DECISIONS.md` `ARC-66`).
//!
//! ```text
//! id            fishing
//! section       fishing     on a place     { catch: <item key>, minutes: 30..=240 }
//!                                           catch must be an Item (refused at load otherwise)
//!               seeds       fishing-spot   the place, its catch kind and minutes   (SystemInternal)
//! owns          FishingSpot  on the place   from fishing-spot
//!               Angler       on a person    the spot and when the catch is due
//! action        fish         no target; a complete affordance with no spatial requirement, offered to
//!                            a living person present at a spot, not already fishing, who can carry
//!                            one more
//!               refusals     not a living person, or a target → NoSupportedInteraction
//!                            not at a spot → TooFarAway · already fishing → Busy
//!                            cannot carry one more → PreconditionFailed
//!               resolve      fishing-started to the angler; its reduction starts one `catch` process
//! process       catch        woken once, at the due instant: if the angler is still at that spot and
//!                            can carry one more, inventory's items-produced (one of the catch kind)
//!                            and fishing-ended { caught: true }; otherwise fishing-ended
//!                            { caught: false }. Either way the Angler is cleared and the process ends
//! biographical  fishing-ended
//! discloses     nothing
//! depends on    presence, inventory
//! ```
//!
//! A world that does not enable `fishing` offers `fish` nowhere and answers it `Unavailable`; nothing
//! else changes (MineWorld's `INV-10`, `AC-2`).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod codec;
mod offer;
mod section;

pub mod action;
pub mod component;
pub mod event;
pub mod process;
pub mod system;

pub use action::Fish;
pub use component::{Angler, FishingSpot};
pub use event::{FishingEnded, FishingSpotted, FishingStarted};
pub use process::{Catch, CatchState};
pub use section::AuthoredSpot;
pub use system::{BIOGRAPHICAL, FishingSystem};

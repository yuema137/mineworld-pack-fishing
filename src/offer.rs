//! Who may fish, and where: the one rule asked by the offer, by validation and by the catch.

use mineworld_contracts::{
    EntityId, EntityType, LifecycleState, PersonId, PlaceId, Rejection, SpatialRequirement,
};
use mineworld_kernel::WorldRead;
use mineworld_presence::{Offer, Presence};

use crate::action::Fish;
use crate::component::{Angler, FishingSpot};

/// `entity` as a living Person, or [`None`].
pub(crate) fn living_person(world: &WorldRead<'_>, entity: EntityId) -> Option<PersonId> {
    let record = world.entity(entity)?;
    if record.lifecycle() == LifecycleState::Destroyed {
        return None;
    }
    PersonId::new(record.id(), record.entity_type())
        .ok()
        .filter(|_| record.entity_type() == EntityType::Person)
}

/// The place presence says `person` is in, if it is a fishing spot, with the spot.
pub(crate) fn spot_of(world: &WorldRead<'_>, person: EntityId) -> Option<(PlaceId, FishingSpot)> {
    let place = world.component::<Presence>(person)?.location().place();
    let spot = world.component::<FishingSpot>(place.entity_id())?;
    Some((place, *spot))
}

/// Whether `actor` may begin fishing now, in order: a living Person with no target; at a spot; not
/// already fishing; able to carry one more (inventory's own question).
pub(crate) fn admit(
    world: &WorldRead<'_>,
    actor: EntityId,
    target: Option<EntityId>,
) -> Result<(PersonId, PlaceId, FishingSpot), Rejection> {
    let angler = living_person(world, actor).ok_or(Rejection::NoSupportedInteraction)?;
    if target.is_some() {
        return Err(Rejection::NoSupportedInteraction);
    }
    let (place, spot) = spot_of(world, actor).ok_or(Rejection::TooFarAway)?;
    if world.component::<Angler>(actor).is_some() {
        return Err(Rejection::Busy);
    }
    if !mineworld_inventory::can_take(world, actor, 1) {
        return Err(Rejection::PreconditionFailed);
    }
    Ok((angler, place, spot))
}

/// One complete `fish`, with no spatial requirement, to whoever [`admit`] would accept — and nothing
/// to anybody else, so the unchanged paced controller attempts only what will be accepted.
pub(crate) fn offers(
    world: &WorldRead<'_>,
    observer: EntityId,
    target: Option<EntityId>,
) -> Vec<Offer> {
    if admit(world, observer, target).is_err() {
        return Vec::new();
    }
    vec![Offer::complete(&Fish {}, SpatialRequirement::NONE).expect("a fish encodes")]
}

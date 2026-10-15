//! The `fishing:` section of a place's file, which this pack owns.

use mineworld_authoring::{AuthoredSection, ContentKind, Reference, SectionName, Seeding};
use mineworld_contracts::{
    EntityId, EntityKey, EntityType, ItemId, PlaceId, Rejection, Visibility,
};
use mineworld_kernel::Emission;
use serde::Deserialize;

use crate::codec;
use crate::event::FishingSpotted;
use crate::system::FishingSystem;

/// The shortest catch, in minutes.
pub const SHORTEST: u32 = 30;

/// The longest catch, in minutes.
pub const LONGEST: u32 = 240;

/// A fishing spot: what a person standing here catches, and how long a catch takes.
///
/// ```yaml
/// fishing:
///   catch: fish        # an item key: what is caught here
///   minutes: 60        # how long a catch takes, 30 to 240
/// ```
///
/// Minutes outside `30..=240` are refused as the section is decoded, with its line and column. The
/// schema is the section's entry in MineWorld's generated reference (MineWorld `ARC-90`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(try_from = "RawSpot")]
#[schemars(with = "RawSpot", example = serde_json::json!({ "catch": "fish", "minutes": 60 }))]
pub struct AuthoredSpot {
    catch: EntityKey,
    minutes: u32,
}

/// The fields as written, before the minutes are checked.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct RawSpot {
    /// What is caught here: an item key.
    #[schemars(with = "String")]
    catch: EntityKey,
    /// How long one catch takes, in minutes: 30 to 240.
    #[schemars(range(min = 30, max = 240))]
    minutes: u32,
}

impl TryFrom<RawSpot> for AuthoredSpot {
    type Error = String;

    fn try_from(raw: RawSpot) -> Result<Self, String> {
        if !(SHORTEST..=LONGEST).contains(&raw.minutes) {
            return Err(format!(
                "a catch takes {SHORTEST} to {LONGEST} minutes, not {}",
                raw.minutes
            ));
        }
        Ok(Self {
            catch: raw.catch,
            minutes: raw.minutes,
        })
    }
}

impl AuthoredSection for FishingSystem {
    const SECTION: SectionName = SectionName::from_static("fishing");
    const CARRIED_BY: &'static [ContentKind] = &[ContentKind::Place];

    type Authored = AuthoredSpot;

    /// The catch is an Item; the loader refuses any other key by name before a world exists.
    fn references(authored: &AuthoredSpot) -> Vec<Reference<'_>> {
        vec![Reference {
            key: &authored.catch,
            entity_type: EntityType::Item,
        }]
    }

    /// One `fishing-spot` about the place whose file it is.
    fn seed(
        seeding: &Seeding<'_, '_>,
        subject: EntityId,
        authored: &AuthoredSpot,
    ) -> Result<Vec<Emission>, Rejection> {
        let refused = |_| Rejection::PreconditionFailed;
        let entity_type = seeding
            .world()
            .entity(subject)
            .map(|record| record.entity_type())
            .ok_or(Rejection::PreconditionFailed)?;
        let place = PlaceId::new(subject, entity_type).map_err(refused)?;
        let catch = seeding
            .resolve(&authored.catch, EntityType::Item)
            .ok_or(Rejection::PreconditionFailed)?;
        let catch = ItemId::new(catch, EntityType::Item).map_err(refused)?;
        Ok(vec![
            Emission::new::<FishingSpotted>(
                codec::encode(&FishingSpotted::new(place, catch, authored.minutes)),
                Visibility::SystemInternal,
            )
            .about(vec![subject])
            .at_place(place),
        ])
    }
}

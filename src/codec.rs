//! This pack's payload encoding: JSON, its own.

use mineworld_contracts::{ActionIntent, ContractError, Event, EventRecord, Rejection};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::action::Fish;

/// Encodes a payload this pack declared; infallible for its structs of ids, times and integers.
pub(crate) fn encode<T: Serialize>(value: &T) -> Vec<u8> {
    serde_json::to_vec(value).expect("this pack's payloads are JSON-representable by construction")
}

/// Reads one of this pack's event payloads back as `E`.
pub(crate) fn event_payload<E: Event + DeserializeOwned>(
    record: &EventRecord,
) -> Result<E, ContractError> {
    let payload = record.payload_for::<E>()?;
    serde_json::from_slice(payload).map_err(|_| ContractError::EventTypeMismatch {
        expected: E::EVENT_TYPE,
        actual: record.event_type().clone(),
    })
}

/// Reads this pack's own state for a process back.
pub(crate) fn state<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    serde_json::from_slice(bytes).ok()
}

/// Reads a request as `fish`; anything else this pack was asked is a precondition it failed.
pub(crate) fn read_fish(intent: &ActionIntent) -> Result<Fish, Rejection> {
    let payload = intent
        .payload()
        .payload_for::<Fish>()
        .map_err(|_| Rejection::PreconditionFailed)?;
    serde_json::from_slice(payload).map_err(|_| Rejection::PreconditionFailed)
}

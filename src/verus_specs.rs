//! The crate's one spec module, compiled only by the verifier: the specs of outside types and functions, and the spec
//! functions and lemmas several files share. Nothing here runs, and it defines no macro. Each spec here is an
//! assumption: give it a `// TRUSTED: <why>` comment directly above it. A plan reuses a spec declared here and never
//! declares one again.
use vstd::prelude::*;

verus! {

// TRUSTED: gives Verus the variants of the crate's own Severity enum, which stays outside verus! because Verus refuses its serde Deserialize derive; it only names the seven variants rustc already checks.
#[verifier::external_type_specification]
pub struct ExSeverity(crate::models::Severity);

// TRUSTED: makes uuid's Uuid an opaque type to Verus; no proof reads inside an id, and rustc checks every use.
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExUuid(uuid::Uuid);

// TRUSTED: makes chrono's Utc an opaque type to Verus; it is a zero-size time zone marker that no proof reads.
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExUtc(chrono::Utc);

// TRUSTED: names chrono's TimeZone trait to Verus with no methods, so DateTime<Tz> can have a type spec; no proof calls a TimeZone method.
#[verifier::external_trait_specification]
pub trait ExTimeZone: Sized + Clone {
    type ExternalTraitSpecificationFor: chrono::TimeZone;
    type Offset: chrono::Offset;
}

// TRUSTED: names chrono's Offset trait to Verus with no methods, because TimeZone names it; no proof calls an Offset method.
#[verifier::external_trait_specification]
pub trait ExOffset: Sized + Clone + core::fmt::Debug {
    type ExternalTraitSpecificationFor: chrono::Offset;
}

// TRUSTED: makes chrono's DateTime<Utc> an opaque type to Verus; no proof compares or reads a time, and rustc checks every use.
#[verifier::external_type_specification]
#[verifier::external_body]
#[verifier::reject_recursive_types(Tz)]
pub struct ExDateTime<Tz: chrono::TimeZone>(chrono::DateTime<Tz>);

// TRUSTED: gives Verus the variants of the crate's own AlertType, which stays outside verus! because Verus refuses its serde derives; it only names the variants rustc already checks.
#[verifier::external_type_specification]
pub struct ExAlertType(crate::models::AlertType);

// TRUSTED: gives Verus the variants of the crate's own AlertStatus, which stays outside verus! because Verus refuses its serde derives; it only names the variants rustc already checks.
#[verifier::external_type_specification]
pub struct ExAlertStatus(crate::models::AlertStatus);

// TRUSTED: gives Verus the fields of the crate's own Alert, which stays outside verus! because Verus refuses its serde derives; it only names the fields rustc already checks.
#[verifier::external_type_specification]
pub struct ExAlert(crate::models::Alert);

// TRUSTED: chrono's clock; the proofs assume only that it returns a time, and the alert tests run it.
pub assume_specification[ chrono::Utc::now ]() -> chrono::DateTime<chrono::Utc>;

// TRUSTED: gives Verus the fields of the crate's own LogEntry, which stays outside verus! because Verus refuses its serde derives; it only names the fields rustc already checks, so tests can read sequence.
#[verifier::external_type_specification]
pub struct ExLogEntry(crate::models::LogEntry);

// TRUSTED: makes the crate's own Deduplicator an opaque type to Verus, so its SimHash functions can sit in a verified impl; no proof reads its fields (maps, queue, clock), and its tests run on the real type.
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExDeduplicator(crate::pipeline::dedup::Deduplicator);

} // verus!

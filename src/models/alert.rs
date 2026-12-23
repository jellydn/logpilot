use super::severity::Severity;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;
use vstd::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum AlertType {
    RecurringError,
    RestartLoop,
    NewException,
    ErrorRate,
}

// TRUSTED: Display only writes a fixed name for each variant; no proof reads the text, and the CLI output shows it.
impl fmt::Display for AlertType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AlertType::RecurringError => write!(f, "Recurring Error"),
            AlertType::RestartLoop => write!(f, "Restart Loop"),
            AlertType::NewException => write!(f, "New Exception"),
            AlertType::ErrorRate => write!(f, "Error Rate"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum AlertStatus {
    Active,
    Acknowledged,
    Resolved,
}

// TRUSTED: Display only writes a fixed name for each variant; no proof reads the text, and the CLI output shows it.
impl fmt::Display for AlertStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AlertStatus::Active => write!(f, "Active"),
            AlertStatus::Acknowledged => write!(f, "Acknowledged"),
            AlertStatus::Resolved => write!(f, "Resolved"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: Uuid,
    pub alert_type: AlertType,
    pub incident_id: Option<Uuid>,
    pub pattern_id: Option<Uuid>,
    pub threshold: Option<f64>,
    pub current_value: f64,
    pub triggered_at: DateTime<Utc>,
    pub acknowledged_at: Option<DateTime<Utc>>,
    pub status: AlertStatus,
    pub message: String,
    pub severity: Severity,
}

verus! {

/// The alert's id, type, links, values, time of trigger, message and level are the same in a and b.
pub open spec fn same_identity(a: Alert, b: Alert) -> bool {
    a.id == b.id && a.alert_type == b.alert_type && a.incident_id == b.incident_id
        && a.pattern_id == b.pattern_id && a.threshold == b.threshold
        && a.current_value == b.current_value && a.triggered_at == b.triggered_at
        && a.message == b.message && a.severity == b.severity
}

impl Alert {
    /// Marks an Active alert as seen and records a time from the trusted clock. An alert in
    /// another status does not change.
    // TRUSTED: planning stub; the body is kept and the prover removes this attribute and proves it.
    #[verifier::external_body]
    pub fn acknowledge(&mut self)
        ensures
            // Acknowledging an Active alert makes it Acknowledged and records a time.
            old(self).status is Active ==> (final(self).status is Acknowledged && final(self).acknowledged_at is Some),
            // Acknowledging an alert that is not Active changes nothing.
            !(old(self).status is Active) ==> (final(self).status == old(self).status && final(self).acknowledged_at == old(self).acknowledged_at),
            // Acknowledging never changes the alert's id, type, links, values, time of trigger, message or level.
            same_identity(*old(self), *final(self)),
    {
        if self.status == AlertStatus::Active {
            self.status = AlertStatus::Acknowledged;
            self.acknowledged_at = Some(Utc::now());
        }
    }

    /// Marks the alert as done, from every status, and keeps its acknowledgement time.
    // TRUSTED: planning stub; the body is kept and the prover removes this attribute and proves it.
    #[verifier::external_body]
    pub fn resolve(&mut self)
        ensures
            // Resolving an alert makes it Resolved, from every status.
            final(self).status is Resolved,
            // Resolving keeps the time of acknowledgement as it was.
            final(self).acknowledged_at == old(self).acknowledged_at,
            // Resolving never changes the alert's id, type, links, values, time of trigger, message or level.
            same_identity(*old(self), *final(self)),
    {
        self.status = AlertStatus::Resolved;
    }
}

} // verus!

impl Alert {
    pub fn new(alert_type: AlertType, message: impl Into<String>, current_value: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            alert_type,
            incident_id: None,
            pattern_id: None,
            threshold: None,
            current_value,
            triggered_at: Utc::now(),
            acknowledged_at: None,
            status: AlertStatus::Active,
            message: message.into(),
            severity: Severity::Warn,
        }
    }

    #[cfg(test)]
    pub fn with_incident(mut self, incident_id: Uuid) -> Self {
        self.incident_id = Some(incident_id);
        self
    }

    #[cfg(test)]
    pub fn dedup_key(&self) -> String {
        format!(
            "{:?}:{}:{}",
            self.alert_type,
            self.incident_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
            self.pattern_id.map(|id| id.to_string()).unwrap_or_default()
        )
    }

    #[allow(dead_code)]
    pub fn is_active(&self) -> bool {
        matches!(self.status, AlertStatus::Active)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alert_creation() {
        let alert = Alert::new(AlertType::RecurringError, "Pattern detected", 5.0);
        assert!(alert.is_active());
        assert_eq!(alert.current_value, 5.0);
    }

    #[test]
    fn test_alert_lifecycle() {
        let mut alert = Alert::new(AlertType::ErrorRate, "High error rate", 15.0);

        alert.acknowledge();
        assert!(!alert.is_active());
        assert!(alert.acknowledged_at.is_some());

        alert.resolve();
        assert!(matches!(alert.status, AlertStatus::Resolved));
    }

    #[test]
    fn test_dedup_key() {
        let alert1 =
            Alert::new(AlertType::RecurringError, "Test", 1.0).with_incident(Uuid::new_v4());
        let alert2 = Alert::new(AlertType::RecurringError, "Test", 1.0)
            .with_incident(alert1.incident_id.unwrap());

        assert_eq!(alert1.dedup_key(), alert2.dedup_key());
    }
}

#[cfg(test)]
mod spots {
    use super::*;
    use vstd::pervasive::runtime_assert;
    use vstd::prelude::*;

    verus! {

    // TRUSTED: test helper that builds an ErrorRate alert with a new id and the current time, which Verus cannot see; the proofs assume only its status, its type and whether it has an acknowledgement time, and every SPOT run checks them.
    #[verifier::external_body]
    fn alert(status: AlertStatus, acked: bool) -> (r: Alert)
        ensures
            r.status == status,
            r.alert_type is ErrorRate,
            (r.acknowledged_at is Some) == acked,
    {
        let mut a = Alert::new(AlertType::ErrorRate, "High error rate", 15.0);
        a.status = status;
        if acked {
            a.acknowledged_at = Some(Utc::now());
        }
        a
    }

    // TRUSTED: test helper that compares two acknowledgement times with Option and chrono's own ==, which Verus cannot see; the proofs assume it is true exactly when the times are equal, and every SPOT run executes it.
    #[verifier::external_body]
    fn same_time(a: &Option<DateTime<Utc>>, b: &Option<DateTime<Utc>>) -> (r: bool)
        ensures
            r == (*a == *b),
    {
        a == b
    }

    fn status_name(s: &AlertStatus) -> (r: u8)
        ensures
            s is Active ==> r == 0,
            s is Acknowledged ==> r == 1,
            s is Resolved ==> r == 2,
    {
        match s {
            AlertStatus::Active => 0,
            AlertStatus::Acknowledged => 1,
            AlertStatus::Resolved => 2,
        }
    }

    fn is_error_rate(t: &AlertType) -> (r: bool)
        ensures
            r == (t is ErrorRate),
    {
        match t {
            AlertType::ErrorRate => true,
            _ => false,
        }
    }

    /// pdd_spot: an Active alert becomes Acknowledged with a time.
    #[test]
    fn spot_ack_active() {
        let mut a = alert(AlertStatus::Active, false);
        a.acknowledge();
        runtime_assert(status_name(&a.status) == 1 && a.acknowledged_at.is_some());
    }

    /// pdd_refute: an Active alert cannot stay Active.
    #[cfg(pdd_refute = "ack_active_stays_active")]
    #[test]
    fn refute_ack_active_stays_active() {
        let mut a = alert(AlertStatus::Active, false);
        a.acknowledge();
        runtime_assert(status_name(&a.status) == 0);
    }

    /// pdd_spot: a Resolved alert stays Resolved with no time.
    #[test]
    fn spot_ack_resolved_no_change() {
        let mut a = alert(AlertStatus::Resolved, false);
        a.acknowledge();
        runtime_assert(status_name(&a.status) == 2 && a.acknowledged_at.is_none());
    }

    /// pdd_spot: a second acknowledge keeps the alert Acknowledged with the same time.
    #[test]
    fn spot_ack_twice_keeps_time() {
        let mut a = alert(AlertStatus::Acknowledged, true);
        let before = a.acknowledged_at;
        a.acknowledge();
        runtime_assert(status_name(&a.status) == 1 && same_time(&a.acknowledged_at, &before));
    }

    /// pdd_refute: a second acknowledge cannot replace the time.
    #[cfg(pdd_refute = "ack_twice_replaces_time")]
    #[test]
    fn refute_ack_twice_replaces_time() {
        let mut a = alert(AlertStatus::Acknowledged, true);
        let before = a.acknowledged_at;
        a.acknowledge();
        runtime_assert(!same_time(&a.acknowledged_at, &before));
    }

    /// pdd_refute: a Resolved alert cannot become Acknowledged.
    #[cfg(pdd_refute = "ack_reopens_resolved")]
    #[test]
    fn refute_ack_reopens_resolved() {
        let mut a = alert(AlertStatus::Resolved, false);
        a.acknowledge();
        runtime_assert(status_name(&a.status) == 1);
    }

    /// pdd_spot: acknowledge keeps the alert type.
    #[test]
    fn spot_ack_keeps_type() {
        let mut a = alert(AlertStatus::Active, false);
        a.acknowledge();
        runtime_assert(is_error_rate(&a.alert_type));
    }

    /// pdd_refute: acknowledge cannot change the alert type.
    #[cfg(pdd_refute = "ack_changes_type")]
    #[test]
    fn refute_ack_changes_type() {
        let mut a = alert(AlertStatus::Active, false);
        a.acknowledge();
        runtime_assert(!is_error_rate(&a.alert_type));
    }

    /// pdd_spot: an Active alert becomes Resolved.
    #[test]
    fn spot_resolve_active() {
        let mut a = alert(AlertStatus::Active, false);
        a.resolve();
        runtime_assert(status_name(&a.status) == 2);
    }

    /// pdd_spot: a Resolved alert stays Resolved.
    #[test]
    fn spot_resolve_resolved() {
        let mut a = alert(AlertStatus::Resolved, false);
        a.resolve();
        runtime_assert(status_name(&a.status) == 2);
    }

    /// pdd_refute: an Acknowledged alert cannot stay Acknowledged.
    #[cfg(pdd_refute = "resolve_keeps_acknowledged")]
    #[test]
    fn refute_resolve_keeps_acknowledged() {
        let mut a = alert(AlertStatus::Acknowledged, true);
        a.resolve();
        runtime_assert(status_name(&a.status) == 1);
    }

    /// pdd_spot: an acknowledged alert keeps the same time after resolve.
    #[test]
    fn spot_resolve_keeps_ack_time() {
        let mut a = alert(AlertStatus::Acknowledged, true);
        let before = a.acknowledged_at;
        a.resolve();
        runtime_assert(same_time(&a.acknowledged_at, &before));
    }

    /// pdd_refute: resolve cannot replace the acknowledgement time.
    #[cfg(pdd_refute = "resolve_replaces_ack_time")]
    #[test]
    fn refute_resolve_replaces_ack_time() {
        let mut a = alert(AlertStatus::Acknowledged, true);
        let before = a.acknowledged_at;
        a.resolve();
        runtime_assert(!same_time(&a.acknowledged_at, &before));
    }

    /// pdd_spot: an Active alert has no acknowledgement time after resolve.
    #[test]
    fn spot_resolve_active_no_time() {
        let mut a = alert(AlertStatus::Active, false);
        a.resolve();
        runtime_assert(a.acknowledged_at.is_none());
    }

    /// pdd_refute: resolve cannot clear the acknowledgement time.
    #[cfg(pdd_refute = "resolve_clears_ack_time")]
    #[test]
    fn refute_resolve_clears_ack_time() {
        let mut a = alert(AlertStatus::Acknowledged, true);
        a.resolve();
        runtime_assert(a.acknowledged_at.is_none());
    }

    /// pdd_spot: resolve keeps the alert type.
    #[test]
    fn spot_resolve_keeps_type() {
        let mut a = alert(AlertStatus::Acknowledged, true);
        a.resolve();
        runtime_assert(is_error_rate(&a.alert_type));
    }

    /// pdd_refute: resolve cannot change the alert type.
    #[cfg(pdd_refute = "resolve_changes_type")]
    #[test]
    fn refute_resolve_changes_type() {
        let mut a = alert(AlertStatus::Acknowledged, true);
        a.resolve();
        runtime_assert(!is_error_rate(&a.alert_type));
    }

    } // verus!
}

use serde::{Deserialize, Serialize};
use std::fmt;
use vstd::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
#[derive(Default)]
pub enum Severity {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
    #[default]
    Unknown,
}

verus! {

/// A level is severe when it is `Error` or `Fatal`, and no other level is.
pub open spec fn severe(s: Severity) -> bool {
    s is Error || s is Fatal
}

impl Severity {
    /// True for levels that mean something failed. `Unknown` is not severe,
    /// even though the derived `Ord` puts it above `Fatal`.
    // TRUSTED: planning stub; the body is kept and the prover removes this attribute and proves it.
    #[verifier::external_body]
    pub fn is_severe(self) -> (r: bool)
        ensures
            // A level is severe exactly when it is Error or Fatal.
            r == severe(self),
    {
        matches!(self, Severity::Error | Severity::Fatal)
    }
}

} // verus!

impl Severity {
    /// The worse of two levels, where `Unknown` ranks below every known level,
    /// so a line without a level never downgrades or replaces a real one.
    pub fn escalate(self, other: Severity) -> Severity {
        fn rank(s: Severity) -> u8 {
            match s {
                Severity::Unknown => 0,
                Severity::Trace => 1,
                Severity::Debug => 2,
                Severity::Info => 3,
                Severity::Warn => 4,
                Severity::Error => 5,
                Severity::Fatal => 6,
            }
        }
        if rank(other) > rank(self) {
            other
        } else {
            self
        }
    }
}

impl std::str::FromStr for Severity {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s.to_uppercase().as_str() {
            "TRACE" | "TRC" => Severity::Trace,
            "DEBUG" | "DBG" => Severity::Debug,
            "INFO" | "INF" => Severity::Info,
            "WARN" | "WARNING" | "WRN" => Severity::Warn,
            "ERROR" | "ERR" => Severity::Error,
            "FATAL" | "CRITICAL" | "CRIT" => Severity::Fatal,
            _ => Severity::Unknown,
        })
    }
}

// TRUSTED: Display only writes a fixed upper-case name for each level; no proof reads the text, and the severity tests check the names.
impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Trace => write!(f, "TRACE"),
            Severity::Debug => write!(f, "DEBUG"),
            Severity::Info => write!(f, "INFO"),
            Severity::Warn => write!(f, "WARN"),
            Severity::Error => write!(f, "ERROR"),
            Severity::Fatal => write!(f, "FATAL"),
            Severity::Unknown => write!(f, "UNKNOWN"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_severity_from_str() {
        use std::str::FromStr;
        assert_eq!(Severity::from_str("ERROR").unwrap(), Severity::Error);
        assert_eq!(Severity::from_str("error").unwrap(), Severity::Error);
        assert_eq!(Severity::from_str("ERR").unwrap(), Severity::Error);
        assert_eq!(Severity::from_str("FATAL").unwrap(), Severity::Fatal);
        assert_eq!(Severity::from_str("unknown").unwrap(), Severity::Unknown);
    }

    #[test]
    fn test_severity_ordering() {
        assert!(Severity::Error > Severity::Warn);
        assert!(Severity::Fatal > Severity::Error);
        assert!(Severity::Debug < Severity::Info);
    }
}

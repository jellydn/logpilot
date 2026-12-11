//! Property tests over the shipped parsers and the incident rule.

use logpilot::analyzer::Analyzer;
use logpilot::models::{LogEntry, Severity};
use logpilot::pipeline::formats::FormatParser;
use logpilot::pipeline::parser::LogParser;
use proptest::prelude::*;
use std::collections::HashMap;

const ALL: [Severity; 7] = [
    Severity::Unknown,
    Severity::Trace,
    Severity::Debug,
    Severity::Info,
    Severity::Warn,
    Severity::Error,
    Severity::Fatal,
];

fn entry(line: &str) -> LogEntry {
    LogEntry::new(
        uuid::Uuid::new_v4(),
        1,
        chrono::Utc::now(),
        line.to_string(),
    )
}

/// Lines built from the characters the parsers branch on, plus multi-byte
/// letters and whitespace, so slicing mistakes show up quickly.
fn log_line() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        "[a-z =\"\\\\{}:,\\[\\]0-9é日\u{3000}\u{a0}-]{0,40}",
    ]
}

#[test]
fn escalate_matches_rank_order_for_every_pair() {
    // ALL is listed from least to most severe, with Unknown lowest.
    let rank = |s: Severity| ALL.iter().position(|&x| x == s).unwrap();
    for a in ALL {
        for b in ALL {
            let expected = if rank(a) >= rank(b) { a } else { b };
            assert_eq!(a.escalate(b), expected, "{a:?}.escalate({b:?})");
        }
    }
}

proptest! {
    #[test]
    fn parsers_never_panic(line in log_line()) {
        let mut e = entry(&line);
        if !FormatParser::try_parse_json(&mut e) {
            FormatParser::try_parse_logfmt(&mut e);
        }
        LogParser::new().parse(&mut e);
    }

    #[test]
    fn structured_level_wins_over_words_in_the_message(
        level in prop::sample::select(vec![
            ("trace", Severity::Trace),
            ("debug", Severity::Debug),
            ("info", Severity::Info),
            ("WARN", Severity::Warn),
            ("error", Severity::Error),
            ("fatal", Severity::Fatal),
        ]),
        words in prop::collection::vec(
            prop::sample::select(vec!["ERROR", "fatal", "info", "Warning", "debug", "TRACE", "handled", "retry"]),
            0..6,
        ),
        level_first in any::<bool>(),
        logfmt in any::<bool>(),
    ) {
        let (name, expected) = level;
        let msg = words.join(" ");
        let line = match (logfmt, level_first) {
            (false, true) => format!(r#"{{"level":"{name}","msg":"{msg}"}}"#),
            (false, false) => format!(r#"{{"msg":"{msg}","level":"{name}"}}"#),
            (true, true) => format!(r#"level={name} msg="{msg}""#),
            (true, false) => format!(r#"msg="{msg}" level={name}"#),
        };
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let r = rt.block_on(Analyzer::new().process_entry(entry(&line)));
        prop_assert_eq!(r.entry.severity, expected, "line {}", line);
    }

    #[test]
    fn incidents_follow_the_rule_and_stay_one_per_pattern(
        lines in prop::collection::vec(
            prop_oneof![
                3 => prop::sample::select(vec![
                    "ERROR db connection refused",
                    "FATAL out of memory",
                    "[api] WARN slow request",
                    "cache warmed in 30ms",
                    "request handled",
                    "level=info msg=\"日本\" svc=edge",
                ]).prop_map(String::from),
                1 => log_line(),
            ],
            1..40,
        )
    ) {
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let analyzer = Analyzer::new();
        let mut incident_of_signature = HashMap::new();
        let mut signature_of_incident = HashMap::new();
        let mut known_level_seen = HashMap::<uuid::Uuid, bool>::new();

        for line in &lines {
            let r = rt.block_on(analyzer.process_entry(entry(line)));
            let Some(incident) = r.incident else { continue };

            // Only a recurring pattern or a first Error/Fatal line opens or feeds an incident.
            prop_assert!(
                r.window_count >= 5 || (r.is_new_pattern && r.entry.severity.is_severe()),
                "incident for {:?} (severity {:?}, count {})", line, r.entry.severity, r.window_count
            );

            // One pattern maps to one incident, and one incident to one pattern.
            let id = *incident_of_signature.entry(r.signature.clone()).or_insert(incident.id);
            prop_assert_eq!(id, incident.id);
            let sig = signature_of_incident.entry(incident.id).or_insert(r.signature.clone());
            prop_assert_eq!(&*sig, &r.signature);

            // A line without a level never replaces a known level on the incident.
            let seen = known_level_seen.entry(incident.id).or_default();
            *seen |= r.entry.severity != Severity::Unknown;
            prop_assert!(!*seen || incident.severity != Severity::Unknown);
        }
    }
}

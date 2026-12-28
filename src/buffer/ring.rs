//! Ring buffer implementation for in-memory log storage
//!
//! Provides O(1) insertion and eviction with circular buffer semantics

use crate::models::LogEntry;
use std::collections::VecDeque;
use vstd::prelude::*;

verus! {

/// Fixed-size ring buffer with time-based eviction
pub struct RingBuffer {
    capacity: usize,
    buffer: VecDeque<LogEntry>,
    /// Retention duration in minutes
    retention_minutes: u32,
}

impl RingBuffer {
    /// The entries of the buffer, oldest first.
    pub closed spec fn entries_spec(&self) -> Seq<LogEntry> {
        self.buffer@
    }

    /// The most entries the buffer may hold.
    pub closed spec fn capacity_spec(&self) -> usize {
        self.capacity
    }

    /// The retention time in minutes.
    pub closed spec fn retention_spec(&self) -> u32 {
        self.retention_minutes
    }

    /// Creates an empty buffer with the given capacity and retention.
    pub fn new(capacity: usize, retention_minutes: u32) -> (r: Self)
        requires
            // A buffer has room for at least one entry.
            capacity > 0,
        ensures
            // Note: a new buffer is empty and keeps the settings it was given.
            r.entries_spec().len() == 0 && r.capacity_spec() == capacity && r.retention_spec() == retention_minutes,
    {
        // Callers outside verus! are not checked, so refuse capacity 0 at run time too.
        assert!(capacity > 0, "RingBuffer capacity must be at least 1");
        Self {
            capacity,
            buffer: VecDeque::with_capacity(capacity),
            retention_minutes,
        }
    }

    /// Adds an entry at the end of the buffer. When the buffer is full, it first drops
    /// the oldest entry. The buffer is read as the sequence of its entries, oldest first.
    pub fn push(&mut self, entry: LogEntry)
        requires
            // The buffer has room for at least one entry.
            old(self).capacity_spec() > 0,
            // The buffer holds no more entries than its capacity.
            old(self).entries_spec().len() <= old(self).capacity_spec(),
        ensures
            // After a push, the buffer holds no more entries than its capacity.
            final(self).entries_spec().len() <= final(self).capacity_spec(),
            // A full buffer drops its oldest entry first, and the new entry goes at the end.
            old(self).entries_spec().len() == old(self).capacity_spec() ==> final(self).entries_spec() == old(self).entries_spec().drop_first().push(entry),
            // A buffer with room keeps every entry, and the new entry goes at the end.
            old(self).entries_spec().len() < old(self).capacity_spec() ==> final(self).entries_spec() == old(self).entries_spec().push(entry),
            // A push never changes the capacity or the retention time.
            final(self).capacity_spec() == old(self).capacity_spec() && final(self).retention_spec() == old(self).retention_spec(),
    {
        // Remove oldest if at capacity
        if self.buffer.len() >= self.capacity {
            self.buffer.pop_front();
        }
        self.buffer.push_back(entry);
    }

    /// Gets all entries in the buffer, oldest first.
    pub fn entries(&self) -> (r: &VecDeque<LogEntry>)
        ensures
            // Note: the entries are the buffer's own sequence.
            r@ == self.entries_spec(),
    {
        &self.buffer
    }

    /// Gets the number of entries.
    pub fn len(&self) -> (r: usize)
        ensures
            // Note: the size is the number of entries.
            r == self.entries_spec().len(),
    {
        self.buffer.len()
    }

    /// Gets the capacity.
    pub fn capacity(&self) -> (r: usize)
        ensures
            // Note: the capacity is the stored setting.
            r == self.capacity_spec(),
    {
        self.capacity
    }

    /// Gets the retention time in minutes. Only the tests read it.
    #[cfg(test)]
    fn retention_minutes(&self) -> (r: u32)
        ensures
            // Note: the retention is the stored setting.
            r == self.retention_spec(),
    {
        self.retention_minutes
    }
}

} // verus!

impl RingBuffer {
    /// Get entries since a specific timestamp
    pub fn entries_since(&self, since: chrono::DateTime<chrono::Utc>) -> Vec<&LogEntry> {
        self.buffer
            .iter()
            .filter(|e| e.timestamp >= since)
            .collect()
    }

    /// Get entries for a specific pane
    pub fn entries_for_pane(&self, pane_id: uuid::Uuid) -> Vec<&LogEntry> {
        self.buffer
            .iter()
            .filter(|e| e.pane_id == pane_id)
            .collect()
    }

    /// Clean up old entries based on retention policy
    pub fn cleanup(&mut self) {
        let cutoff = chrono::Utc::now() - chrono::Duration::minutes(self.retention_minutes as i64);
        while let Some(entry) = self.buffer.front() {
            if entry.timestamp < cutoff {
                self.buffer.pop_front();
            } else {
                break;
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    /// Clear all entries
    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    /// Get entries by severity
    pub fn entries_by_severity(&self, severity: crate::models::Severity) -> Vec<&LogEntry> {
        self.buffer
            .iter()
            .filter(|e| e.severity == severity)
            .collect()
    }

    /// Get the newest entry
    pub fn newest(&self) -> Option<&LogEntry> {
        self.buffer.back()
    }

    /// Get the oldest entry
    pub fn oldest(&self) -> Option<&LogEntry> {
        self.buffer.front()
    }
}

// TRUSTED: Default calls the verified RingBuffer::new(10000, 30), so the buffer it makes has capacity 10000 and meets push's preconditions; no proof calls Default itself.
impl Default for RingBuffer {
    fn default() -> Self {
        Self::new(10000, 30) // Default: 10k entries, 30 min retention
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Severity;
    use chrono::Utc;
    use std::collections::HashMap;
    use uuid::Uuid;

    fn create_test_entry(content: &str, severity: Severity) -> LogEntry {
        LogEntry {
            id: Uuid::new_v4(),
            pane_id: Uuid::new_v4(),
            sequence: 1,
            timestamp: Utc::now(),
            severity,
            service: None,
            raw_content: content.to_string(),
            parsed_fields: HashMap::new(),
            received_at: Utc::now(),
        }
    }

    #[test]
    fn test_ring_buffer_push_and_get() {
        let mut buffer = RingBuffer::new(10, 30);
        let entry = create_test_entry("test", Severity::Info);

        buffer.push(entry.clone());

        assert_eq!(buffer.len(), 1);
        assert_eq!(buffer.newest().unwrap().raw_content, "test");
    }

    #[test]
    fn test_ring_buffer_capacity_eviction() {
        let mut buffer = RingBuffer::new(5, 30);

        for i in 0..10 {
            buffer.push(create_test_entry(&format!("entry {}", i), Severity::Info));
        }

        assert_eq!(buffer.len(), 5);
        // Oldest should be entry 5
        assert!(buffer.oldest().unwrap().raw_content.contains("entry 5"));
    }

    #[test]
    fn test_ring_buffer_entries_by_severity() {
        let mut buffer = RingBuffer::new(10, 30);

        buffer.push(create_test_entry("info msg", Severity::Info));
        buffer.push(create_test_entry("error msg", Severity::Error));
        buffer.push(create_test_entry("fatal msg", Severity::Fatal));

        let errors = buffer.entries_by_severity(Severity::Error);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].raw_content.contains("error"));

        let fatals = buffer.entries_by_severity(Severity::Fatal);
        assert_eq!(fatals.len(), 1);
    }

    #[test]
    fn test_ring_buffer_entries_since() {
        let mut buffer = RingBuffer::new(10, 30);
        let now = Utc::now();

        // Add old entry
        let mut old_entry = create_test_entry("old", Severity::Info);
        old_entry.timestamp = now - chrono::Duration::minutes(10);
        buffer.push(old_entry);

        // Add new entry
        let new_entry = create_test_entry("new", Severity::Info);
        buffer.push(new_entry);

        // Get entries since 5 minutes ago
        let recent = buffer.entries_since(now - chrono::Duration::minutes(5));
        assert_eq!(recent.len(), 1);
        assert!(recent[0].raw_content.contains("new"));
    }

    #[test]
    fn test_ring_buffer_cleanup() {
        let mut buffer = RingBuffer::new(10, 1); // 1 minute retention
        let now = Utc::now();

        // Add old entry
        let mut old_entry = create_test_entry("old", Severity::Info);
        old_entry.timestamp = now - chrono::Duration::minutes(5);
        buffer.push(old_entry);

        // Add new entry
        let new_entry = create_test_entry("new", Severity::Info);
        buffer.push(new_entry);

        assert_eq!(buffer.len(), 2);

        // Cleanup
        buffer.cleanup();

        // Old entry should be removed
        assert_eq!(buffer.len(), 1);
        assert!(buffer.entries()[0].raw_content.contains("new"));
    }
}

#[cfg(test)]
mod spots {
    use super::*;
    use vstd::pervasive::runtime_assert;

    verus! {

    // TRUSTED: test helper that builds a log entry with a new id and the current time, which Verus cannot see; the proofs assume only that the entry has the given sequence number, and every SPOT run checks it.
    #[verifier::external_body]
    fn entry(sequence: u64) -> (r: LogEntry)
        ensures
            r.sequence == sequence,
    {
        LogEntry {
            id: uuid::Uuid::new_v4(),
            pane_id: uuid::Uuid::new_v4(),
            sequence,
            timestamp: chrono::Utc::now(),
            severity: crate::models::Severity::Info,
            service: None,
            raw_content: String::new(),
            parsed_fields: std::collections::HashMap::new(),
            received_at: chrono::Utc::now(),
        }
    }

    /// pdd_spot: three pushes into a buffer of two leave two entries.
    #[test]
    fn spot_push_full_stays_at_capacity() {
        let mut b = RingBuffer::new(2, 30);
        b.push(entry(1));
        b.push(entry(2));
        b.push(entry(3));
        runtime_assert(b.len() == 2);
    }

    /// pdd_refute: a full buffer cannot grow past its capacity.
    #[cfg(pdd_refute = "push_full_grows")]
    #[test]
    fn refute_push_full_grows() {
        let mut b = RingBuffer::new(2, 30);
        b.push(entry(1));
        b.push(entry(2));
        b.push(entry(3));
        runtime_assert(b.len() == 3);
    }

    /// pdd_spot: a full buffer of 1 and 2 gets 3 and holds 2 then 3.
    #[test]
    fn spot_full_drops_oldest() {
        let mut b = RingBuffer::new(2, 30);
        b.push(entry(1));
        b.push(entry(2));
        b.push(entry(3));
        let e = b.entries();
        runtime_assert(e[0].sequence == 2 && e[1].sequence == 3);
    }

    /// pdd_refute: a full buffer cannot drop its newest entry.
    #[cfg(pdd_refute = "full_drops_newest")]
    #[test]
    fn refute_full_drops_newest() {
        let mut b = RingBuffer::new(2, 30);
        b.push(entry(1));
        b.push(entry(2));
        b.push(entry(3));
        let e = b.entries();
        runtime_assert(e[0].sequence == 1 && e[1].sequence == 3);
    }

    /// pdd_spot: a buffer of 1 with room gets 2 and holds 1 then 2.
    #[test]
    fn spot_room_keeps_all() {
        let mut b = RingBuffer::new(3, 30);
        b.push(entry(1));
        b.push(entry(2));
        let e = b.entries();
        runtime_assert(e.len() == 2 && e[0].sequence == 1 && e[1].sequence == 2);
    }

    /// pdd_refute: a buffer with room cannot drop an entry.
    #[cfg(pdd_refute = "room_drops_oldest")]
    #[test]
    fn refute_room_drops_oldest() {
        let mut b = RingBuffer::new(3, 30);
        b.push(entry(1));
        b.push(entry(2));
        let e = b.entries();
        runtime_assert(e.len() == 1);
    }

    /// pdd_spot: a push keeps capacity 5 and retention 30 minutes.
    #[test]
    fn spot_push_keeps_settings() {
        let mut b = RingBuffer::new(5, 30);
        b.push(entry(1));
        runtime_assert(b.capacity() == 5 && b.retention_minutes() == 30);
    }

    /// pdd_refute: a push cannot change the capacity.
    #[cfg(pdd_refute = "push_changes_capacity")]
    #[test]
    fn refute_push_changes_capacity() {
        let mut b = RingBuffer::new(5, 30);
        b.push(entry(1));
        runtime_assert(b.capacity() == 6);
    }

    } // verus!
}

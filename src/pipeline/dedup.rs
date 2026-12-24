//! Deduplication using SimHash for fuzzy matching of similar log entries

use crate::models::LogEntry;
use once_cell::sync::Lazy;
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};
use vstd::prelude::*;

// Static compiled regex patterns for performance
static TIMESTAMP_RE: Lazy<regex::Regex> = Lazy::new(|| {
    regex::Regex::new(r"\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2})?")
        .expect("Invalid timestamp regex")
});

static LINENO_RE: Lazy<regex::Regex> =
    Lazy::new(|| regex::Regex::new(r":\d+\b").expect("Invalid line number regex"));

static UUID_RE: Lazy<regex::Regex> = Lazy::new(|| {
    regex::Regex::new(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")
        .expect("Invalid UUID regex")
});

static HEXADDR_RE: Lazy<regex::Regex> =
    Lazy::new(|| regex::Regex::new(r"0x[0-9a-fA-F]+").expect("Invalid hex address regex"));

const MAX_DEDUP_SIGNATURES: usize = 100_000;
/// Default dedup window: entries older than this are stale and evicted
const DEFAULT_DEDUP_WINDOW: Duration = Duration::from_secs(3600); // 1 hour

/// SimHash-based deduplicator for fuzzy matching of log entries
pub struct Deduplicator {
    /// Store hashes of seen entries (signature -> simhash)
    /// Limited to MAX_DEDUP_SIGNATURES to prevent unbounded growth
    signatures: HashMap<String, u64>,
    /// Track when each signature was last seen for TTL eviction
    seen_at: HashMap<String, Instant>,
    /// Threshold for considering two entries similar (Hamming distance)
    similarity_threshold: u32,
    /// FIFO queue for eviction (oldest entries at front)
    insertion_queue: VecDeque<String>,
    /// Dedup window — entries unseen longer than this are evicted
    window: Duration,
    /// Counter for periodic eviction sweeps
    insertion_count: usize,
}

verus! {

/// True when bit `i` of `x` is 1, counting from the least significant bit.
pub open spec fn bit_set(x: u64, i: nat) -> bool {
    (x >> (i as u64)) & 1u64 == 1u64
}

/// The number of bit places below `n` where `a` and `b` differ.
pub open spec fn differing_bits(a: u64, b: u64, n: nat) -> nat
    decreases n,
{
    if n == 0 {
        0
    } else {
        differing_bits(a, b, (n - 1) as nat) + if bit_set(a, (n - 1) as nat) != bit_set(b, (n - 1) as nat) {
            1nat
        } else {
            0nat
        }
    }
}

/// The number of hashes in `hashes` that have bit `i` set.
pub open spec fn ones_at(hashes: Seq<u64>, i: nat) -> nat
    decreases hashes.len(),
{
    if hashes.len() == 0 {
        0
    } else {
        ones_at(hashes.drop_last(), i) + if bit_set(hashes.last(), i) {
            1nat
        } else {
            0nat
        }
    }
}

/// True when more than half of `hashes` have bit `i` set. A tie is false.
pub open spec fn majority_bit(hashes: Seq<u64>, i: nat) -> bool {
    2 * ones_at(hashes, i) > hashes.len()
}

/// 2 to the power n.
pub open spec fn two_pow(n: nat) -> nat
    decreases n,
{
    if n == 0 { 1 } else { 2 * two_pow((n - 1) as nat) }
}

/// The number whose bits below `n` are the majority bits of `hashes`, and whose other bits are 0.
pub open spec fn simhash_value(hashes: Seq<u64>, n: nat) -> nat
    decreases n,
{
    if n == 0 {
        0
    } else {
        simhash_value(hashes, (n - 1) as nat) + if majority_bit(hashes, (n - 1) as nat) {
            two_pow((n - 1) as nat)
        } else {
            0nat
        }
    }
}

/// The words `str::split_whitespace` finds in a text, in order. Verus cannot see its Unicode whitespace rules.
pub uninterp spec fn words_of(text: Seq<char>) -> Seq<Seq<char>>;

/// The 64-bit hash that `DefaultHasher` gives one word.
pub uninterp spec fn word_hash(word: Seq<char>) -> u64;

/// The hash of each word of a text, in the order of the words.
pub open spec fn word_hashes(text: Seq<char>) -> Seq<u64> {
    words_of(text).map_values(|w: Seq<char>| word_hash(w))
}

/// The number of set bits of `x` below `n`, counted in the same order as `differing_bits`.
spec fn set_bits_below(x: u64, n: nat) -> nat
    decreases n,
{
    if n == 0 {
        0
    } else {
        set_bits_below(x, (n - 1) as nat) + if bit_set(x, (n - 1) as nat) {
            1nat
        } else {
            0nat
        }
    }
}

/// vstd's count of ones takes off the lowest bit and counts the rest.
proof fn lemma_count_ones_step(y: u64)
    ensures
        vstd::std_specs::bits::nat_count_ones(y as nat) == (if y & 1u64 == 1u64 { 1nat } else { 0nat }) + vstd::std_specs::bits::nat_count_ones(
            (y >> 1u64) as nat,
        ),
{
    assert(y & 1u64 == y % 2) by (bit_vector);
    assert(y >> 1u64 == y / 2) by (bit_vector);
    reveal_with_fuel(vstd::std_specs::bits::nat_count_ones, 2);
}

/// The ones of `x` are its set bits below `k` plus the ones of `x >> k`.
proof fn lemma_count_ones_shift(x: u64, k: nat)
    requires
        k <= 63,
    ensures
        vstd::std_specs::bits::nat_count_ones(x as nat) == set_bits_below(x, k) + vstd::std_specs::bits::nat_count_ones((x >> (k as u64)) as nat),
    decreases k,
{
    if k == 0 {
        assert(x >> 0u64 == x) by (bit_vector);
    } else {
        let j = (k - 1) as nat;
        let ju = j as u64;
        lemma_count_ones_shift(x, j);
        lemma_count_ones_step(x >> ju);
        assert((x >> ju) >> 1u64 == x >> add(ju, 1u64)) by (bit_vector)
            requires
                ju < 63u64,
        ;
    }
}

/// vstd's count of ones of a u64 is its number of set bits among all 64 bits.
proof fn lemma_count_ones_is_set_bits(x: u64)
    ensures
        vstd::std_specs::bits::nat_count_ones(x as nat) == set_bits_below(x, 64),
{
    lemma_count_ones_shift(x, 63);
    assert(x >> 63u64 == (x >> 63u64) & 1u64) by (bit_vector);
    assert(x >> 63u64 <= 1u64) by (bit_vector);
    reveal_with_fuel(vstd::std_specs::bits::nat_count_ones, 2);
    assert(set_bits_below(x, 64) == set_bits_below(x, 63) + if bit_set(x, 63) {
        1nat
    } else {
        0nat
    });
}

/// The bits where `a` and `b` differ are the set bits of `a ^ b`.
proof fn lemma_differing_bits_is_xor(a: u64, b: u64, n: nat)
    requires
        n <= 64,
    ensures
        differing_bits(a, b, n) == set_bits_below(a ^ b, n),
        set_bits_below(a ^ b, n) <= n,
    decreases n,
{
    if n > 0 {
        lemma_differing_bits_is_xor(a, b, (n - 1) as nat);
        let i = ((n - 1) as nat) as u64;
        assert((((a >> i) & 1u64) == 1u64) != (((b >> i) & 1u64) == 1u64) <==> (((a ^ b) >> i) & 1u64)
            == 1u64) by (bit_vector);
    }
}

/// No more hashes have bit i set than there are hashes.
proof fn lemma_ones_at_bound(hashes: Seq<u64>, i: nat)
    ensures
        ones_at(hashes, i) <= hashes.len(),
    decreases hashes.len(),
{
    if hashes.len() > 0 {
        lemma_ones_at_bound(hashes.drop_last(), i);
    }
}

/// No hashes give a SimHash of 0.
proof fn lemma_simhash_value_empty(hashes: Seq<u64>, n: nat)
    requires
        hashes.len() == 0,
    ensures
        simhash_value(hashes, n) == 0,
    decreases n,
{
    if n > 0 {
        lemma_simhash_value_empty(hashes, (n - 1) as nat);
        assert(ones_at(hashes, (n - 1) as nat) == 0);
    }
}

/// two_pow(i) is the u64 value 1 << i for each bit place i.
proof fn lemma_two_pow_is_shl(i: u64)
    requires
        i < 64,
    ensures
        two_pow(i as nat) == (1u64 << i) as nat,
    decreases i,
{
    if i == 0 {
        assert(1u64 << 0u64 == 1u64) by (bit_vector);
    } else {
        let j = (i - 1) as u64;
        lemma_two_pow_is_shl(j);
        assert(1u64 << j <= 0x4000_0000_0000_0000u64 && 1u64 << i == add(1u64 << j, 1u64 << j))
            by (bit_vector)
            requires
                0u64 < i < 64u64,
                j == sub(i, 1u64),
        ;
    }
}

impl Deduplicator {
    /// Computes the 64-bit SimHash of a text: bit i is 1 when more than half of the
    /// text's words have bit i set in their hash. The words and their hashes come from
    /// the trusted `split_words` and `hash_word`.
    fn compute_simhash(text: &str) -> (r: u64)
        requires
            // The text has at most i32::MAX characters, so no bit counter can overflow.
            text@.len() <= i32::MAX,
        ensures
            // Bit i of the simhash is 1 exactly when more than half of the text's word hashes have bit i set.
            r == simhash_value(word_hashes(text@), 64),
            // An empty text has SimHash 0.
            text@.len() == 0 ==> r == 0,
    {
        let words = Self::split_words(text);
        let mut hashes: Vec<u64> = Vec::with_capacity(words.len());
        let mut k: usize = 0;
        while k < words.len()
            invariant
                k <= words@.len(),
                hashes@.len() == k,
                words@.map_values(|w: &str| w@) == words_of(text@),
                forall|j: int| 0 <= j < k ==> #[trigger] hashes@[j] == word_hash(words@[j]@),
            decreases words@.len() - k,
        {
            hashes.push(Self::hash_word(words[k]));
            k += 1;
        }
        proof {
            assert(words@.map_values(|w: &str| w@).len() == words@.len());
            assert forall|j: int| 0 <= j < hashes@.len() implies #[trigger] hashes@[j] == word_hashes(text@)[j] by {
                assert(words@.map_values(|w: &str| w@)[j] == words@[j]@);
            }
            assert(hashes@ =~= word_hashes(text@));
            if text@.len() == 0 {
                lemma_simhash_value_empty(hashes@, 64);
            }
        }
        Self::simhash_from_hashes(&hashes)
    }

    /// Builds a SimHash from word hashes: bit i is 1 when more than half of the hashes
    /// have bit i set. A tie, and an empty list, give 0 for that bit.
    fn simhash_from_hashes(hashes: &[u64]) -> (r: u64)
        requires
            // There are at most i32::MAX hashes, so no bit counter can overflow.
            hashes@.len() <= i32::MAX,
        ensures
            // Bit i of the simhash is 1 exactly when more than half of the hashes have bit i set.
            r == simhash_value(hashes@, 64),
    {
        // Counter i holds (hashes with bit i set) - (hashes with bit i clear).
        let mut hash_vector = [0i32; 64];

        let mut k: usize = 0;
        while k < hashes.len()
            invariant
                k <= hashes@.len(),
                hashes@.len() <= i32::MAX,
                forall|j: int|
                    0 <= j < 64 ==> hash_vector@[j] as int == 2 * ones_at(hashes@.take(k as int), j as nat)
                        - k,
            decreases hashes@.len() - k,
        {
            let word_hash = hashes[k];
            proof {
                assert(hashes@.take(k + 1).drop_last() =~= hashes@.take(k as int));
                assert forall|j: nat| ones_at(hashes@.take(k as int), j) <= k by {
                    lemma_ones_at_bound(hashes@.take(k as int), j);
                }
            }
            let mut i: usize = 0;
            while i < 64
                invariant
                    i <= 64,
                    k < hashes@.len(),
                    hashes@.len() <= i32::MAX,
                    word_hash == hashes@[k as int],
                    hashes@.take(k + 1).drop_last() =~= hashes@.take(k as int),
                    forall|j: nat| ones_at(hashes@.take(k as int), j) <= k,
                    forall|j: int|
                        i <= j < 64 ==> hash_vector@[j] as int == 2 * ones_at(
                            hashes@.take(k as int),
                            j as nat,
                        ) - k,
                    forall|j: int|
                        0 <= j < i ==> hash_vector@[j] as int == 2 * ones_at(
                            hashes@.take(k + 1),
                            j as nat,
                        ) - (k + 1),
                decreases 64 - i,
            {
                let shift = i as u64;
                assert((word_hash >> shift) & 1u64 <= 1u64) by (bit_vector);
                let bit = ((word_hash >> shift) & 1) as i32;
                if bit == 1 {
                    hash_vector[i] += 1;
                } else {
                    hash_vector[i] -= 1;
                }
                i += 1;
            }
            k += 1;
        }
        assert(hashes@.take(hashes@.len() as int) =~= hashes@);

        // Bit i is 1 when its counter is positive, that is, when most hashes have bit i set.
        let mut simhash: u64 = 0;
        let mut i: usize = 0;
        while i < 64
            invariant
                i <= 64,
                forall|j: int|
                    0 <= j < 64 ==> hash_vector@[j] as int == 2 * ones_at(hashes@, j as nat)
                        - hashes@.len(),
                simhash as nat == simhash_value(hashes@, i as nat),
                (simhash as nat) < two_pow(i as nat),
            decreases 64 - i,
        {
            let shift = i as u64;
            proof {
                lemma_two_pow_is_shl(shift);
            }
            if hash_vector[i] > 0 {
                assert(1u64 << shift <= 0x8000_0000_0000_0000u64) by (bit_vector)
                    requires
                        shift < 64u64,
                ;
                assert(simhash | (1u64 << shift) == add(simhash, 1u64 << shift)) by (bit_vector)
                    requires
                        shift < 64u64,
                        simhash < (1u64 << shift),
                ;
                let ghost old = simhash;
                simhash |= 1u64 << shift;
                assert(old as nat + (1u64 << shift) as nat <= u64::MAX);
                assert(simhash as nat == old as nat + two_pow(i as nat));
            }
            assert(hash_vector@[i as int] > 0 <==> majority_bit(hashes@, i as nat));
            assert(simhash_value(hashes@, (i + 1) as nat) == simhash_value(hashes@, i as nat) + if majority_bit(
                hashes@,
                i as nat,
            ) {
                two_pow(i as nat)
            } else {
                0nat
            });
            i += 1;
        }

        simhash
    }

    // TRUSTED: str::split_whitespace and collect are standard library code with no Verus spec; the proofs assume only that the words are words_of(text) and that there are no more words than characters, and test_split_words_counts checks both on real text.
    #[verifier::external_body]
    fn split_words(text: &str) -> (r: Vec<&str>)
        ensures
            r@.map_values(|w: &str| w@) == words_of(text@),
            words_of(text@).len() <= text@.len(),
    {
        text.split_whitespace().collect()
    }

    // TRUSTED: DefaultHasher is the standard library's SipHash with fixed keys; the proofs assume only that the hash is a function of the word, and test_identical_strings_same_hash checks that one text always gives one hash.
    #[verifier::external_body]
    fn hash_word(word: &str) -> (r: u64)
        ensures
            r == word_hash(word@),
    {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        word.hash(&mut hasher);
        hasher.finish()
    }

    /// Counts the bit places where two 64-bit hashes differ.
    fn hamming_distance(a: u64, b: u64) -> (r: u32)
        ensures
            // The distance is the number of the 64 bit places where the two hashes differ.
            r == differing_bits(a, b, 64),
    {
        proof {
            lemma_count_ones_is_set_bits(a ^ b);
            lemma_differing_bits_is_xor(a, b, 64);
        }
        (a ^ b).count_ones()
    }
}

} // verus!

impl Deduplicator {
    pub fn new() -> Self {
        Self {
            signatures: HashMap::with_capacity(MAX_DEDUP_SIGNATURES),
            seen_at: HashMap::with_capacity(MAX_DEDUP_SIGNATURES),
            similarity_threshold: 3, // Allow up to 3 bits difference
            insertion_queue: VecDeque::with_capacity(MAX_DEDUP_SIGNATURES),
            window: DEFAULT_DEDUP_WINDOW,
            insertion_count: 0,
        }
    }

    /// Evict oldest entries when size limit reached (proper FIFO)
    fn evict_if_needed(&mut self) {
        if self.signatures.len() >= MAX_DEDUP_SIGNATURES {
            // Remove oldest 20% of entries from front of FIFO queue
            let to_remove = (MAX_DEDUP_SIGNATURES / 5).max(1);

            for _ in 0..to_remove {
                if let Some(key) = self.insertion_queue.pop_front() {
                    // Only remove from signatures if key matches (handles duplicates in queue)
                    self.signatures.remove(&key);
                    self.seen_at.remove(&key);
                }
            }
        }
    }

    /// Evict entries older than the dedup window (TTL-based sweep).
    /// Called periodically (every N insertions or when map exceeds threshold).
    fn evict_stale(&mut self) {
        let cutoff = Instant::now() - self.window;
        // Collect keys to avoid borrowing issues with retain
        let stale_keys: Vec<String> = self
            .seen_at
            .iter()
            .filter(|(_, seen_at)| **seen_at < cutoff)
            .map(|(k, _)| k.clone())
            .collect();

        if stale_keys.is_empty() {
            return;
        }

        for key in stale_keys {
            self.signatures.remove(&key);
            self.seen_at.remove(&key);
        }
        // Also clean the FIFO queue (best-effort — full compaction deferred)
        self.insertion_queue
            .retain(|k| self.signatures.contains_key(k));
    }

    /// Normalize content for deduplication (remove variable parts like timestamps, line numbers)
    fn normalize_content(content: &str) -> String {
        let mut normalized = content.to_string();

        // Remove timestamps
        normalized = TIMESTAMP_RE
            .replace_all(&normalized, "[TIMESTAMP]")
            .to_string();

        // Remove line numbers from stack traces (e.g., ":123" or ":123)")
        normalized = LINENO_RE.replace_all(&normalized, ": [LINE]").to_string();

        // Remove UUIDs
        normalized = UUID_RE.replace_all(&normalized, "[UUID]").to_string();

        // Remove hex addresses
        normalized = HEXADDR_RE.replace_all(&normalized, "[ADDR]").to_string();

        normalized
    }

    /// Check if an entry is a duplicate of a previously seen entry
    /// Returns the signature of the matching entry if found
    pub fn find_duplicate(&self, entry: &LogEntry) -> Option<String> {
        let normalized = Self::normalize_content(&entry.raw_content);
        let hash = Self::compute_simhash(&normalized);

        // Check against all known signatures
        for (signature, known_hash) in &self.signatures {
            let distance = Self::hamming_distance(hash, *known_hash);
            if distance <= self.similarity_threshold {
                return Some(signature.clone());
            }
        }

        None
    }

    /// Add an entry to the deduplication index
    pub fn add_signature(&mut self, entry: &LogEntry, signature: String) {
        // Periodic TTL sweep — every 10k insertions or at size threshold
        self.insertion_count += 1;
        if self.insertion_count % 10_000 == 0 || self.signatures.len() > MAX_DEDUP_SIGNATURES / 2 {
            self.evict_stale();
        }

        // Evict old entries if at capacity
        self.evict_if_needed();

        let normalized = Self::normalize_content(&entry.raw_content);
        let hash = Self::compute_simhash(&normalized);
        self.signatures.insert(signature.clone(), hash);
        self.seen_at.insert(signature.clone(), Instant::now());
        self.insertion_queue.push_back(signature);
    }

    /// Get the number of unique signatures stored
    pub fn signature_count(&self) -> usize {
        self.signatures.len()
    }
}

// TRUSTED: Default only calls Deduplicator::new, plain Rust outside verus!; no proof reads a Deduplicator's fields.
impl Default for Deduplicator {
    fn default() -> Self {
        Self::new()
    }
}

/// Generate a signature from content (simple hash for now)
pub fn generate_signature(content: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let normalized = Deduplicator::normalize_content_static(content);

    let mut hasher = DefaultHasher::new();
    normalized.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

impl Deduplicator {
    /// Static version of normalize_content for use in generate_signature
    fn normalize_content_static(content: &str) -> String {
        let mut normalized = content.to_string();

        // Use the same static regexes for consistency
        normalized = TIMESTAMP_RE
            .replace_all(&normalized, "[TIMESTAMP]")
            .to_string();

        normalized = LINENO_RE.replace_all(&normalized, ": [LINE]").to_string();

        normalized = UUID_RE.replace_all(&normalized, "[UUID]").to_string();

        normalized
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_words_counts() {
        // Words come in order, and never more words than characters, also with Unicode whitespace.
        let cases = [
            "",
            "   ",
            "a",
            "error at  db\tpool",
            "x\u{00A0}y\u{3000}z",
            "é ü",
        ];
        for text in cases {
            let words = Deduplicator::split_words(text);
            assert_eq!(words, text.split_whitespace().collect::<Vec<_>>());
            assert!(words.len() <= text.chars().count(), "{:?}", text);
        }
        assert_eq!(
            Deduplicator::split_words("error at  db\tpool"),
            vec!["error", "at", "db", "pool"]
        );
    }

    #[test]
    fn test_simhash_similarity() {
        let text1 = "ERROR: Connection refused at Database.java:45";
        let text2 = "ERROR: Connection refused at Database.java:47";
        let text3 = "INFO: Server started successfully";

        let hash1 = Deduplicator::compute_simhash(text1);
        let hash2 = Deduplicator::compute_simhash(text2);
        let hash3 = Deduplicator::compute_simhash(text3);

        // Similar texts should have small Hamming distance
        let dist12 = Deduplicator::hamming_distance(hash1, hash2);
        let dist13 = Deduplicator::hamming_distance(hash1, hash3);

        assert!(dist12 < dist13, "Similar texts should be closer");
    }

    #[test]
    fn test_normalize_content() {
        let content = "2024-01-15T10:30:00Z ERROR: Failed at File.java:123";
        let normalized = Deduplicator::normalize_content_static(content);

        assert!(!normalized.contains("2024-01-15"));
        assert!(!normalized.contains(":123"));
        assert!(normalized.contains("[TIMESTAMP]"));
        assert!(normalized.contains(": [LINE]"));
    }

    #[test]
    fn test_deduplicate_similar_entries() {
        let mut dedup = Deduplicator::new();

        let entry1 = LogEntry::new(
            uuid::Uuid::new_v4(),
            1,
            chrono::Utc::now(),
            "ERROR: NullPointer at Controller.java:45".to_string(),
        );

        let entry2 = LogEntry::new(
            uuid::Uuid::new_v4(),
            2,
            chrono::Utc::now(),
            "ERROR: NullPointer at Controller.java:48".to_string(),
        );

        // Add first entry
        let sig1 = generate_signature(&entry1.raw_content);
        dedup.add_signature(&entry1, sig1.clone());

        // Second entry should be detected as duplicate
        let duplicate = dedup.find_duplicate(&entry2);
        assert!(duplicate.is_some(), "Similar entries should match");
    }

    // ── Property-based tests ───────────────────────────────────────────

    /// Property: identical strings always produce the same hash
    #[test]
    fn test_identical_strings_same_hash() {
        for text in [
            "ERROR: Connection refused",
            "INFO: Server started on port 8080",
            "WARN: Disk usage at 85% on /dev/sda1",
            "",
            "x",
        ] {
            let h1 = Deduplicator::compute_simhash(text);
            let h2 = Deduplicator::compute_simhash(text);
            assert_eq!(
                h1, h2,
                "identical input '{}' produced different hashes",
                text
            );
            assert_eq!(
                Deduplicator::hamming_distance(h1, h2),
                0,
                "distance should be 0 for identical hash"
            );
        }
    }

    /// Property: completely different strings have distinct hashes
    #[test]
    fn test_completely_different_strings_distinct() {
        let pairs = [
            ("ERROR: Database timeout", "INFO: User login successful"),
            ("FATAL: Out of memory", "DEBUG: Cache hit ratio 0.95"),
            ("WARN: Retry attempt 3/5", "TRACE: Entering function foo()"),
            (
                "ERROR: NullPointerException at line 42",
                "Starting warmup phase for node-7",
            ),
        ];

        for (a, b) in pairs {
            let h1 = Deduplicator::compute_simhash(a);
            let h2 = Deduplicator::compute_simhash(b);
            let dist = Deduplicator::hamming_distance(h1, h2);
            assert!(
                dist > 3,
                "completely different texts should not match (got distance {}):\n  '{}'\n  '{}'",
                dist,
                a,
                b
            );
        }
    }

    /// Property: strings differing by one word should be similar
    #[test]
    fn test_single_word_difference_similar() {
        let template = "ERROR: Connection to database {} failed after 5000ms";
        let text1 = template.replace("{}", "users");
        let text2 = template.replace("{}", "orders");

        let h1 = Deduplicator::compute_simhash(&text1);
        let h2 = Deduplicator::compute_simhash(&text2);
        let dist = Deduplicator::hamming_distance(h1, h2);

        assert!(
            dist <= 10,
            "texts differing by one word should be similar (got distance {})",
            dist
        );
    }

    /// Property: SimHash distance is symmetric
    #[test]
    fn test_hamming_distance_symmetric() {
        let text_a = "ERROR: Service health check failed";
        let text_b = "INFO: Service health check passed";

        let ha = Deduplicator::compute_simhash(text_a);
        let hb = Deduplicator::compute_simhash(text_b);

        assert_eq!(
            Deduplicator::hamming_distance(ha, hb),
            Deduplicator::hamming_distance(hb, ha),
            "Hamming distance should be symmetric"
        );
    }

    /// Property: SimHash distance satisfies triangle inequality
    #[test]
    fn test_hamming_distance_triangle_inequality() {
        let t1 = "ERROR: foo failed";
        let t2 = "ERROR: bar failed";
        let t3 = "INFO: baz started";

        let h1 = Deduplicator::compute_simhash(t1);
        let h2 = Deduplicator::compute_simhash(t2);
        let h3 = Deduplicator::compute_simhash(t3);

        let d12 = Deduplicator::hamming_distance(h1, h2);
        let d23 = Deduplicator::hamming_distance(h2, h3);
        let d13 = Deduplicator::hamming_distance(h1, h3);

        assert!(
            d13 <= d12 + d23,
            "triangle inequality violated: d13={}, d12={}, d23={}",
            d13,
            d12,
            d23
        );
    }

    /// Property: normalizing then hashing is consistent with
    /// normalizing during deduplication
    #[test]
    fn test_normalization_is_idempotent() {
        let content = "2024-01-15T10:30:00Z User 1234abcd failed login at File.java:45";

        let once = Deduplicator::normalize_content_static(content);
        let twice = Deduplicator::normalize_content_static(&once);

        assert_eq!(
            once, twice,
            "normalize_content should be idempotent (no double-replacement)"
        );
    }

    /// Property: normalization handles UUIDs (static mode doesn't handle hex addresses)
    #[test]
    fn test_normalize_uuid_and_hex() {
        // normalize_content_static replaces timestamps, line numbers, and UUIDs
        // but not hex addresses (that's in normalize_content only)
        let content = "ERROR [550e8400-e29b-41d4-a716-446655440000] at 0x7fff5fbff7d0";

        let normalized = Deduplicator::normalize_content_static(content);

        assert!(
            !normalized.contains("550e8400"),
            "UUID should be replaced: {}",
            normalized
        );
        assert!(normalized.contains("[UUID]"));
        // Hex addresses are NOT replaced in the static version (only in the full version)
        assert!(
            normalized.contains("0x7fff"),
            "hex address is preserved in static normalize"
        );

        // normalize_content (instance method) handles hex addresses
        assert!(
            HEXADDR_RE.is_match(content),
            "content should match hex address pattern"
        );
    }

    /// Property: TTL eviction removes entries older than the dedup window
    #[test]
    fn test_ttl_eviction() {
        let mut dedup = Deduplicator::new();

        // Add an entry
        let entry = LogEntry::new(
            uuid::Uuid::new_v4(),
            1,
            chrono::Utc::now(),
            "ERROR: test".to_string(),
        );
        dedup.add_signature(&entry, "sig-1".to_string());

        assert_eq!(dedup.signature_count(), 1);

        // Manually age out the entry in seen_at
        dedup.seen_at.insert(
            "sig-1".to_string(),
            Instant::now() - Duration::from_secs(3601),
        );

        // Force a TTL sweep
        dedup.evict_stale();

        assert_eq!(
            dedup.signature_count(),
            0,
            "stale entries should be evicted after dedup window"
        );
    }

    /// Property: empty content produces a valid hash
    #[test]
    fn test_empty_content_hash() {
        let hash = Deduplicator::compute_simhash("");
        // Empty string should produce hash 0 (all bits 0)
        assert_eq!(hash, 0, "empty content should produce zero simhash");
    }

    /// Property: single word is consistent
    #[test]
    fn test_single_word_consistency() {
        let word = "ERROR";
        let h1 = Deduplicator::compute_simhash(word);
        let h2 = Deduplicator::compute_simhash(word);
        assert_eq!(h1, h2);
    }
}

#[cfg(test)]
mod spots {
    use super::*;
    use vstd::pervasive::runtime_assert;

    verus! {

    /// pdd_spot: two equal hashes have distance 0.
    #[test]
    fn spot_equal_hashes_zero() {
        let r = Deduplicator::hamming_distance(0, 0);
        assert(differing_bits(0, 0, 64) == 0) by (compute);
        runtime_assert(r == 0);
    }

    /// pdd_spot: 1011 and 0001 have distance 2.
    #[test]
    fn spot_two_bits_differ() {
        let r = Deduplicator::hamming_distance(0b1011, 0b0001);
        assert(differing_bits(0b1011, 0b0001, 64) == 2) by (compute);
        runtime_assert(r == 2);
    }

    /// pdd_spot: 0 and u64::MAX have distance 64.
    #[test]
    fn spot_all_bits_differ() {
        let r = Deduplicator::hamming_distance(0, u64::MAX);
        assert(differing_bits(0, 0xffff_ffff_ffff_ffff, 64) == 64) by (compute);
        runtime_assert(r == 64);
    }

    /// pdd_spot: only the top bit differs.
    #[test]
    fn spot_top_bit_counts() {
        let r = Deduplicator::hamming_distance(0x8000_0000_0000_0000u64, 0);
        assert(differing_bits(0x8000_0000_0000_0000, 0, 64) == 1) by (compute);
        runtime_assert(r == 1);
    }

    /// pdd_refute: 1011 and 0001 cannot have distance 3.
    #[cfg(pdd_refute = "two_bits_is_three")]
    #[test]
    fn refute_two_bits_is_three() {
        let r = Deduplicator::hamming_distance(0b1011, 0b0001);
        assert(differing_bits(0b1011, 0b0001, 64) == 2) by (compute);
        runtime_assert(r == 3);
    }

    /// pdd_refute: two equal hashes cannot have distance 1.
    #[cfg(pdd_refute = "equal_is_one")]
    #[test]
    fn refute_equal_is_one() {
        let r = Deduplicator::hamming_distance(5, 5);
        assert(differing_bits(5, 5, 64) == 0) by (compute);
        runtime_assert(r == 1);
    }

    /// pdd_spot: no hashes give SimHash 0.
    #[test]
    fn spot_no_hashes_is_zero() {
        let h: [u64; 0] = [];
        assert(h@ =~= Seq::<u64>::empty());
        let r = Deduplicator::simhash_from_hashes(&h);
        assert(simhash_value(Seq::<u64>::empty(), 64) == 0) by (compute);
        runtime_assert(r == 0);
    }

    /// pdd_spot: hashes 101, 100 and 001 give 101.
    #[test]
    fn spot_majority_of_three() {
        let h = [0b101u64, 0b100u64, 0b001u64];
        assert(h@ =~= seq![0b101u64, 0b100u64, 0b001u64]);
        let r = Deduplicator::simhash_from_hashes(&h);
        assert(simhash_value(seq![0b101u64, 0b100u64, 0b001u64], 64) == 0b101) by (compute);
        runtime_assert(r == 0b101);
    }

    /// pdd_spot: hashes 1 and 0 tie and give 0.
    #[test]
    fn spot_tie_gives_zero() {
        let h = [1u64, 0u64];
        assert(h@ =~= seq![1u64, 0u64]);
        let r = Deduplicator::simhash_from_hashes(&h);
        assert(simhash_value(seq![1u64, 0u64], 64) == 0) by (compute);
        runtime_assert(r == 0);
    }

    /// pdd_spot: one hash u64::MAX gives u64::MAX.
    #[test]
    fn spot_one_hash_is_itself() {
        let h = [u64::MAX];
        assert(h@ =~= seq![0xffff_ffff_ffff_ffffu64]);
        let r = Deduplicator::simhash_from_hashes(&h);
        assert(simhash_value(seq![0xffff_ffff_ffff_ffffu64], 64) == 0xffff_ffff_ffff_ffff) by (compute);
        runtime_assert(r == u64::MAX);
    }

    /// pdd_refute: a tie cannot set the bit.
    #[cfg(pdd_refute = "tie_sets_bit")]
    #[test]
    fn refute_tie_sets_bit() {
        let h = [1u64, 0u64];
        assert(h@ =~= seq![1u64, 0u64]);
        let r = Deduplicator::simhash_from_hashes(&h);
        assert(simhash_value(seq![1u64, 0u64], 64) == 0) by (compute);
        runtime_assert(r == 1);
    }

    /// pdd_refute: a majority bit cannot be dropped.
    #[cfg(pdd_refute = "majority_drops_bit")]
    #[test]
    fn refute_majority_drops_bit() {
        let h = [0b101u64, 0b100u64, 0b001u64];
        assert(h@ =~= seq![0b101u64, 0b100u64, 0b001u64]);
        let r = Deduplicator::simhash_from_hashes(&h);
        assert(simhash_value(seq![0b101u64, 0b100u64, 0b001u64], 64) == 0b101) by (compute);
        runtime_assert(r == 0b100);
    }

    /// pdd_spot: an empty text has SimHash 0.
    #[test]
    fn spot_empty_text_is_zero() {
        proof { reveal_strlit(""); }
        let r = Deduplicator::compute_simhash("");
        runtime_assert(r == 0);
    }

    /// pdd_refute: an empty text cannot have SimHash 1.
    #[cfg(pdd_refute = "empty_text_nonzero")]
    #[test]
    fn refute_empty_text_nonzero() {
        proof { reveal_strlit(""); }
        let r = Deduplicator::compute_simhash("");
        runtime_assert(r == 1);
    }

    } // verus!
}

//! Lemmas for the SimHash proofs in `dedup.rs`: they link vstd's `count_ones` and the `u64` bit operations to the
//! spec functions there. The plain build erases every item here, so nothing here runs.
#[cfg(verus_only)]
use super::dedup::{bit_set, differing_bits, ones_at, simhash_value, two_pow};
use vstd::prelude::*;

verus! {

/// The number of set bits of `x` below `n`, counted in the same order as `differing_bits`.
pub open spec fn set_bits_below(x: u64, n: nat) -> nat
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
pub proof fn lemma_count_ones_step(y: u64)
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
pub proof fn lemma_count_ones_shift(x: u64, k: nat)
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
pub proof fn lemma_count_ones_is_set_bits(x: u64)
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
pub proof fn lemma_differing_bits_is_xor(a: u64, b: u64, n: nat)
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
pub proof fn lemma_ones_at_bound(hashes: Seq<u64>, i: nat)
    ensures
        ones_at(hashes, i) <= hashes.len(),
    decreases hashes.len(),
{
    if hashes.len() > 0 {
        lemma_ones_at_bound(hashes.drop_last(), i);
    }
}

/// No hashes give a SimHash of 0.
pub proof fn lemma_simhash_value_empty(hashes: Seq<u64>, n: nat)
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
pub proof fn lemma_two_pow_is_shl(i: u64)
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

} // verus!

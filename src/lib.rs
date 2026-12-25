const MIX_ROUNDS: u64 = 10_000;

/// Mix a seed through a fixed number of rounds.
pub fn mix(seed: u64) -> u64 {
    let mut state = seed;
    for round in 0..MIX_ROUNDS {
        state = (state ^ round)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .rotate_left(27);
    }
    state
}

/// Count the primes below a limit with a sieve.
pub fn count_primes(limit: usize) -> usize {
    let mut composite = vec![false; limit];
    let mut count = 0;
    for number in 2..limit {
        if composite[number] {
            continue;
        }
        count += 1;
        for multiple in (number * number..limit).step_by(number) {
            composite[multiple] = true;
        }
    }
    count
}

/// Sort a generated list of numbers and return the middle one.
pub fn median(length: u64) -> u64 {
    let mut state = 1u64;
    let mut values: Vec<u64> = (0..length)
        .map(|_| {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            state >> 32
        })
        .collect();
    values.sort_unstable();
    values[values.len() / 2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primes_below_one_hundred() {
        assert_eq!(count_primes(100), 25);
    }
}

//! Unit tests for the private helpers of `generation`

use super::*;

#[test]
fn generate_seeds_is_deterministic() {
    assert_eq!(generate_seeds(42), generate_seeds(42));
}

use num_bigint::BigUint;
use num_traits::{One};

fn factorial(n: u32) -> BigUint {
    (1..=n).fold(BigUint::one(), |acc, x| acc * x)
}

pub fn count() {
    let numerator = factorial(21);

    let denominator =
        factorial(6) *
            factorial(5) *
            factorial(3).pow(3) *
            factorial(2) *
            factorial(3) * // for identical 3-groups (3!)
            factorial(3);  // for identical 2-groups (3!)

    let result = numerator / denominator;

    println!("{}", result);
}
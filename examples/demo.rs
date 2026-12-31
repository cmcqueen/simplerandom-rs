//! Demonstration of the `simplerandom` generators and maths functions.
//!
//! Run with: `cargo run --example demo`

use rand_core::Rng;
use simplerandom::RngJumpAhead;

fn demo_generator() {
    let mut s = simplerandom::LFSR113::new(1, 2, 3, 4);
    for _ in 0..4 {
        println!("{}, {:?}", s.next_u32(), s);
    }

    let jumpahead_n = 1_000_000_000_000_000_000_i64;
    s.jumpahead(jumpahead_n);
    println!("jumpahead by {}", jumpahead_n);
    println!("{}, {:?}", s.next_u32(), s);
}

fn demo_maths() {
    println!("wrapping_pow {}", simplerandom::maths::wrapping_pow(123456789_u32, 123456789_u32));
    println!("pow_mod {:#X}", simplerandom::maths::pow_mod(0xDC28D76F_usize,
                                                            0x732E73C3_usize,
                                                            0xEC327D45_usize));
    println!("pow_mod {:#X}", simplerandom::maths::pow_mod(0xDC28D76FFD9338E9D868AF566191DE10_u128,
                                                            0x732E73C316878E244FDFDE4EE623CDCC_u128,
                                                            0xEC327D45470669CC56B547B6FE6888A2_u128));
    println!("wrapping_geom_series {}", simplerandom::maths::wrapping_geom_series(12345_u32, 12345_u32));
}

fn main() {
    demo_generator();

    println!();
    demo_maths();
}

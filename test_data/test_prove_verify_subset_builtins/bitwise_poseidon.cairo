use core::poseidon::poseidon_hash_span;

#[executable]
fn main(n: u32) -> felt252 {
    let mut acc: u32 = 0;
    let mut i: u32 = 0;
    while i < n {
        acc = (acc ^ i) | (i & 5);
        i += 1;
    };
    poseidon_hash_span([acc.into(), n.into()].span())
}

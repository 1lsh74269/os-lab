#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[no_mangle]
fn main() -> i32 {
    println!("This is my own application.");
    println!("1 + 2 + ... + 10 = {}", (1..=10).sum::<i32>());
    println!("My application exits normally.");
    0
}

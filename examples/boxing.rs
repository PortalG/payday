use std::fmt::Display;

use payday::{alloc::{IntoBoxed, ToBoxed}, boxed};

fn main() {
    let x = 32.to_boxed();
    let y = boxed!["hello world! :D"; dyn Display];
    let z = String::new().into_boxed();
}
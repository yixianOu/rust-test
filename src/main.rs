mod select;

use select::{Either, Select};

fn main() {
    let a = async { "A" };
    let b = async { "B" };

    let _ = Select::new(Box::pin(a), Box::pin(b));
    let _ = Either::<i32, &str>::Left(42);

    println!("select types ready");
}

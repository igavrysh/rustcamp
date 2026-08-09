use task_1_5::random::RandomOwned;
use task_1_5::EmailString;

fn main() {
    println!("{:?}", EmailString::new("foobar"));
    println!(
        "{:?}",
        RandomOwned::new([Box::new(1), Box::new(2), Box::new(3)])
    );
}

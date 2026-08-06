use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
}

#[allow(dead_code)]
fn test_mutest() {
    println!("Implement me!");
    let owner1 = Arc::new(Mutex::new("string"));
    let owner2 = owner1.clone();

    println!("started");
    {
        let _value = owner1.lock().unwrap();
        println!("after first lock");
    }

    // owner2 locking scope intersects with owner1 lock's scope.
    {
        let _value = owner2.lock().unwrap();
        println!("after second lock");
    }
}

#[allow(dead_code)]
fn mutex_basic() {
    let m = Mutex::new(5);
    {
        let mut num = m.lock().unwrap();
        *num = 6;
    }

    println!("m = {:?}", m);
}

#[allow(dead_code)]
fn shared_access_to_mutex_t() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        let counter_cloned = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter_cloned.lock().unwrap();

            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
}

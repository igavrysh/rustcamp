use std::cell::Cell;
use std::marker::PhantomData;
use std::rc::Rc;

pub type OnlySync = WindowHandle;
pub type OnlySend<T> = Cell<T>;

pub type SendAndSync = i32;
// Arc<T> is Send & Sync iif T is Send & Sync
// or
// type SendAndSync2 = Arc<i32>;
// or
// type SendAndSync3 = Arc<Mutex<i32>>;

pub type NotSyncNotSend<T> = Rc<T>;

fn main() {
    println!("nope ;P");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_sync_and_send() {
        let mut counter: SendAndSync = 0;
        let handle = thread::spawn(move || {
            counter += 1;

            counter
        });
        let mut counter_mid = handle.join().unwrap();

        thread::scope(|s| {
            let counter_mid_ref = &mut counter_mid;
            s.spawn(|| {
                *counter_mid_ref += 1;
            });
        });

        assert_eq!(counter_mid, 2);
    }

    #[test]
    fn test_send_not_sync() {
        let my_cell = OnlySend::new(1);
        let handle = thread::spawn(move || {
            my_cell.set(2);
            my_cell
        });
        let my_cell_out = handle.join().unwrap();
        assert_eq!(2, my_cell_out.get());

        // Cell<i32> cannot be shared b/w threads safely - cos it allows internal mutability
        // and &Cell<i32> cannot be Send => Cell<i32> is not Sync
        //
        // let shared_cell = Cell::new(2);
        // let shared_cell_ref = &shared_cell;
        // thread::scope(|s| {
        //     thread::spawn(move || {
        //         assert_eq!(2, shared_cell_ref.get());
        //     })
        // });
    }

    #[test]
    fn test_not_send_sync() {
        let dummy_ptr = 0x12345678 as *mut std::ffi::c_void;
        let window = OnlySync::new(dummy_ptr);

        // `*const ()` cannot be sent between threads safely [E0277]
        // block 1:
        //
        // thread::spawn(move || {
        //     assert_eq!(window.is_visible(), true)
        // });

        thread::scope(|s| {
            let window_ref = &window;
            s.spawn(|| {
                assert_eq!(window_ref.is_visible(), true);
            });
        });
    }

    #[test]
    fn test_not_send_not_sync() {
        let rc = NotSyncNotSend::new(42);
        assert_eq!(42, *rc);

        // `Rc<i32>` cannot be sent between threads safely [E0277]
        // `Rc<i32>` cannot be sent between threads safely [E0277]
        // Help: within `{closure@1_concepts/1_8_thread_safety/src/main.rs:98:23: 98:30}`, the trait `Send` is not implemented for `Rc<i32>
        //
        // thread::spawn(move || {
        //     assert_eq!(42, *rc);
        // });

        // `Rc<i32>` cannot be shared between threads safely [E0277]
        // Help: the trait `Sync` is not implemented for `Rc<i32>`
        //
        // thread::scope(|s| {
        //     let rc_ref = &rc;
        //     s.spawn(|| {
        //         let ref_to_val: &i32 = rc_ref;
        //         assert_eq!(*ref_to_val, 42);
        //     });
        // });
    }
}

// e.g. talking to some c lib (win ui, macos cocoa, x11 on linux), where
// handle must stay on the thread that created it (thread affinity)
//
// a handle to an os window that must stay on the main thread (!Send),
// but can be safely queried from worker threads (&WindowHandle is Sync)
pub struct WindowHandle {
    pub ptr: *mut std::ffi::c_void,

    // PhantomData<*const ()> automatically strips Send and Sync
    _thread_affinity: PhantomData<*const ()>,
}

// safe to read or trigger methods on from other threads via shared reference (&)
// 1. manually mare as Sync: it is safe for multiple threads to hold `&WindowHandle`
// and query methods e.g. `.width()`, `.title()`, etc.
unsafe impl Sync for WindowHandle {}

// 2. but it's forbidden to move handle itself to another thread's stack!
// therefore not implementing Send
// rust will automatically treat `WindowHandle` as `!Send`
// this prevents moving ownership of the handle to another thread stack

// uncomment test_not_send_sync block 1 to see error, uncomment line below to stop seeing error
// unsafe impl Send for WindowHandle {}

impl WindowHandle {
    pub fn new(window_ptr: *mut std::ffi::c_void) -> Self {
        Self {
            ptr: window_ptr,
            _thread_affinity: PhantomData,
        }
    }

    pub fn is_visible(&self) -> bool {
        // safe read from raw pointer...
        true
    }
}

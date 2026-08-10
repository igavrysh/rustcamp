use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use task_1::DoubleLinkedList;

struct ThreadTrackingAllocator;

thread_local! {
    static THREAD_ALLOCATED: Cell<isize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for ThreadTrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = System.alloc(layout);
        if !ptr.is_null() {
            THREAD_ALLOCATED.with(|c| c.set(c.get() + layout.size() as isize));
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
        THREAD_ALLOCATED.with(|c| c.set(c.get() - layout.size() as isize));
    }
}

#[global_allocator]
static A: ThreadTrackingAllocator = ThreadTrackingAllocator;

#[test]
fn test_leak_when_lists_created_and_dropped() {
    println!("Warmup...");
    let start = THREAD_ALLOCATED.with(|c| c.get());

    const TRIES: usize = 10_000;
    const LIST_SIZE: usize = 100;

    for _ in 0..TRIES {
        let list = DoubleLinkedList::new();
        for i in 0..LIST_SIZE {
            list.push_front(i);
            list.push_back(i);
        }
    }

    let end = THREAD_ALLOCATED.with(|c| c.get());

    assert_eq!(
        start,
        end,
        "Memory leaked! {} bytes remained allocated.",
        end - start
    );
}

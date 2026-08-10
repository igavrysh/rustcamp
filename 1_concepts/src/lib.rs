use std::mem;
use std::sync::{Arc, Mutex, Weak};
use mem::replace;

// type Link<T> = Option<Arc<Mutex<Node<T>>>>;
// type WeakLink<T> = Option<Weak<Mutex<Node<T>>>>;
//
// #[derive(Debug)]
// pub struct Node<T> {
//     pub value: Option<T>,
//     pub next: Link<T>,
//     pub prev: WeakLink<T>,
// }
//
// #[derive(Debug)]
// pub struct DoubleLinkedList<T> {
//     head: Arc<Mutex<Node<T>>>,
//     tail: Arc<Mutex<Node<T>>>,
// }
//
// impl<T> DoubleLinkedList<T> {
//     pub fn new() -> Self {
//         let head = Arc::new(Mutex::new(Node {
//             value: None,
//             next: None,
//             prev: None,
//         }));
//         let tail = Arc::new(Mutex::new(Node {
//             value: None,
//             next: None,
//             prev: None,
//         }));
//
//         // Head points forward to Tail (Strong Arc)
//         head.lock().unwrap().next = Some(Arc::clone(&tail));
//         // Tail points backward to Head (Weak link)
//         tail.lock().unwrap().prev = Some(Arc::downgrade(&head));
//
//         DoubleLinkedList { head, tail }
//     }
//
//     pub fn push_front(&mut self, value: T) {
//         let head = Arc::clone(&self.head);
//         let mut head_node = head.lock().unwrap();
//
//         // Get current first element (initially tail)
//         let old_first = head_node.next.take().unwrap();
//
//         let new_node = Arc::new(Mutex::new(Node {
//             value: Some(value),
//             next: Some(Arc::clone(&old_first)),      // Strong link forward
//             prev: Some(Arc::downgrade(&self.head)),  // Weak link backward to Head
//         }));
//
//         // Update old first element's backward link to point to new node
//         old_first.lock().unwrap().prev = Some(Arc::downgrade(&new_node));
//
//         // Connect head forward to new node
//         head_node.next = Some(new_node);
//     }
//
//     pub fn push_back(&mut self, value: T) {
//         let tail = Arc::clone(&self.tail);
//         let mut tail_node = tail.lock().unwrap();
//
//         // Upgrade tail's weak prev link to get the current last element before tail
//         let old_last_weak = tail_node.prev.take().unwrap();
//         let old_last_arc = old_last_weak
//             .upgrade()
//             .expect("Head/Node dropped unexpectedly before push_back");
//
//         let new_node = Arc::new(Mutex::new(Node {
//             value: Some(value),
//             next: Some(Arc::clone(&self.tail)),      // Strong link forward to Tail
//             prev: Some(Arc::downgrade(&old_last_arc)),// Weak link backward to old last element
//         }));
//
//         // Point old last element's forward link to new node
//         old_last_arc.lock().unwrap().next = Some(Arc::clone(&new_node));
//
//         // Point tail's backward link to new node (Weak!)
//         tail_node.prev = Some(Arc::downgrade(&new_node));
//     }
// }
//
// impl<T> Drop for DoubleLinkedList<T> {
//     fn drop(&mut self) {
//         // Sequentially disconnect strong `next` links
//         let mut curr_link = replace(&mut self.head.lock().unwrap().next, None);
//
//         while let Some(node_arc) = curr_link {
//             if let Ok(mut node) = node_arc.lock() {
//                 curr_link = replace(&mut node.next, None);
//             } else {
//                 break;
//             }
//         }
//     }
// }

type Link<T> = Option<Arc<Mutex<Node<T>>>>;
type WeakLink<T> = Option<Weak<Mutex<Node<T>>>>;

#[derive(Debug)]
pub struct Node<T> {
    pub value: Option<T>,
    pub next: Link<T>,
    pub prev: WeakLink<T>,
}

#[derive(Debug)]
pub struct DoubleLinkedList<T> {
    head: Arc<Mutex<Node<T>>>,
    tail: Arc<Mutex<Node<T>>>,
}

/// head left, tail right
/// head <- (.prev) - node - (.next) -> tail
impl<T> DoubleLinkedList<T> {
    pub fn new() -> Self {
        let head = Arc::new(Mutex::new(Node {
            value: None,
            next: None,
            prev: None,
        }));
        let tail = Arc::new(Mutex::new(Node {
            value: None,
            next: None,
            prev: Some(Arc::downgrade(&head)),
        }));
        head.lock().unwrap().next = Some(tail.clone());
        Self { head, tail }
    }

    /// head <- (.prev) - node - (.next) -> tail
    pub fn push_front(&self, value: T) {
        let mut left_guard = self.head.lock().unwrap();
        let right_arc = left_guard
            .next
            .clone()
            .expect("at least two nodes - sentinels for 0-sized list");
        let mut right_guard = right_arc.lock().unwrap();
        // here, do I need the same check + loop as in push_back? - probably no...
        // cannot find counterexample as of now...
        let new_node = Arc::new(Mutex::new(Node {
            value: Some(value),
            next: Some(right_arc.clone()),
            prev: Some(Arc::downgrade(&self.head)),
        }));

        left_guard.next = Some(new_node.clone());
        right_guard.prev = Some(Arc::downgrade(&new_node));
    }

    /// head <- (.prev) - node - (.next) -> tail
    pub fn push_back(&self, value: T) {
        loop {
            let left_arc: Arc<Mutex<Node<T>>> =
                {
                    let tail_guard = self.tail.lock().unwrap();
                    tail_guard.prev.as_ref().unwrap().upgrade().expect(
                        "at least two nodes - sentinels at start - sentinels for 0-sized list",
                    )
                };
            // any thread can jump in here, b/w guards
            // e.g. T1 calls push_back() and T2 calls pushback in parallel
            // they both gonna read the same left arc, and without check for
            // invariant - it is gonna one of elems lost
            let mut left_guard = left_arc.lock().unwrap();
            let mut right_guard = self.tail.lock().unwrap();

            let is_still_neighbours = match left_guard.next.as_ref() {
                Some(next_arc) => Arc::ptr_eq(next_arc, &self.tail),
                None => false,
            };

            if !is_still_neighbours {
                // reverse order (stack of resources + lock rebounce + follow rust auto drop order
                drop(right_guard);
                drop(left_guard);
                continue;
            }

            // moving value but this is a happy path, no extra loop runs after this point
            let new_node = Arc::new(Mutex::new(Node {
                value: Some(value),
                next: Some(Arc::clone(&self.tail)),
                prev: Some(Arc::downgrade(&left_arc)),
            }));

            left_guard.next = Some(new_node.clone());
            right_guard.prev = Some(Arc::downgrade(&new_node));

            break;
        }
    }

    /// head <- (.prev) - node - (.next) -> tail
    /// Insisting here that I don't need the loop
    pub fn pop_front(&mut self) -> Option<T> {
        let mut left_guard = self.head.lock().unwrap();

        let target_arc = left_guard.next.clone().unwrap();
        let mut target_guard = target_arc.lock().unwrap();

        if target_guard.value.is_none() {
            // wat, empty
            return None;
        }

        let right_arc = target_guard.next.clone().unwrap();
        let mut right_guard = right_arc.lock().unwrap();

        left_guard.next = Some(Arc::clone(&right_arc));
        right_guard.prev = Some(Arc::downgrade(&self.head));

        target_guard.next = None;
        target_guard.prev = None;

        // still 🤯 why it works and target_guard.value fails with cannot move out of MutexGuard ->
        // e.g. cos option is just a pointer mem swap is performed under the hood
        target_guard.value.take()
    }

    /// head <- (.prev) - node - (.next) -> tail
    pub fn pop_back(&mut self) -> Option<T> {
        loop {
            let (left_arc, target_arc) = {
                let tail_guard = self.tail.lock().unwrap();

                let target_arc =
                    tail_guard.prev.as_ref().unwrap().upgrade().expect(
                        "at least two nodes - sentinels at start - sentinels for 0-sized list",
                    );

                let target_arc_clone = target_arc.clone();
                let target_guard = target_arc_clone.lock().unwrap();

                if target_guard.value.is_none() {
                    return None;
                }

                // other method checking invariant except Arc::ptr_eq
                let left_arc = match target_guard.prev.as_ref().and_then(|w| w.upgrade()) {
                    Some(arc) => arc,
                    None => {
                        drop(target_guard);
                        drop(tail_guard);
                        continue;
                    }
                };

                (left_arc, target_arc)
            };

            let mut left_guard = left_arc.lock().unwrap();
            let mut target_gard = target_arc.lock().unwrap();
            let mut right_guard = self.tail.lock().unwrap();

            let is_left_valid = match left_guard.next.as_ref() {
                Some(next_arc) => Arc::ptr_eq(next_arc, &target_arc),
                None => false,
            };

            if !is_left_valid {
                drop(right_guard);
                drop(target_gard);
                drop(left_guard);
                continue;
            }

            let is_right_valid = match target_gard.next.as_ref() {
                Some(next_arc) => Arc::ptr_eq(next_arc, &self.tail),
                None => false,
            };

            if !is_right_valid {
                drop(right_guard);
                drop(target_gard);
                drop(left_guard);
                continue;
            }

            left_guard.next = Some(Arc::clone(&self.tail));
            right_guard.prev = Some(Arc::downgrade(&left_arc));

            target_gard.next = None;
            target_gard.prev = None;

            let val = target_gard.value.take();

            drop(right_guard);
            drop(target_gard);
            drop(left_guard);

            return val;
        }
    }
}

impl<T> Drop for DoubleLinkedList<T> {
    fn drop(&mut self) {
        // println!("Head strong count before drop: {}", Arc::strong_count(&self.head));
        // println!("Tail strong count before drop: {}", Arc::strong_count(&self.tail));

        let mut curr_link = replace(&mut self.head.lock().unwrap().next, None);
        while let Some(node_arc) = curr_link {
            if let Ok(mut node) = node_arc.lock() {
                curr_link = replace(&mut node.next, None);
            } else {
                panic!("Attempted to drop double-linked list without a lock");
            }
        }
        let _ = replace(&mut self.head.lock().unwrap().next, None);
        let _ = replace(&mut self.tail.lock().unwrap().prev, None);
    }
}

#[cfg(test)]
mod tests {
    use crate::DoubleLinkedList;
    use std::collections::HashSet;
    use std::sync::{Arc, Barrier};
    use std::thread;
    use std::thread::JoinHandle;

    #[test]
    fn test_initial_invariant() {
        let l = DoubleLinkedList::<i32>::new();
        assert!(l.head.lock().unwrap().value.is_none());
        assert!(l.head.lock().unwrap().prev.is_none());
        assert!(l.tail.lock().unwrap().value.is_none());
        assert!(l.tail.lock().unwrap().next.is_none());

        let next_arc = l.head.lock().unwrap().next.as_ref().unwrap().clone();
        assert!(Arc::ptr_eq(&next_arc, &l.tail));

        let prev_arc = l
            .tail
            .lock()
            .unwrap()
            .prev
            .clone()
            .unwrap()
            .upgrade()
            .unwrap();
        assert!(Arc::ptr_eq(&prev_arc, &l.head));
    }

    #[test]
    fn test_simple_push_front_single_node_walk_forward() {
        let l = DoubleLinkedList::<i32>::new();
        l.push_front(1);

        assert_eq!(l.head.lock().unwrap().value, None);
        let mut node_arc = l.head.clone();
        assert!(node_arc.lock().unwrap().prev.as_ref().is_none());

        let mut node_next_arc = node_arc.lock().unwrap().next.as_ref().unwrap().clone();
        let mut node_prev_arc = node_next_arc
            .lock()
            .unwrap()
            .prev
            .clone()
            .unwrap()
            .upgrade()
            .unwrap();
        assert_eq!(Some(1), node_next_arc.lock().unwrap().value);
        assert!(Arc::ptr_eq(&node_arc, &node_prev_arc));

        node_arc = node_next_arc;
        node_next_arc = node_arc.lock().unwrap().next.as_ref().unwrap().clone();
        node_prev_arc = node_next_arc
            .lock()
            .unwrap()
            .prev
            .clone()
            .unwrap()
            .upgrade()
            .unwrap();
        assert_eq!(None, node_next_arc.lock().unwrap().value);
        assert!(node_next_arc.lock().unwrap().next.as_ref().is_none());
        assert!(Arc::ptr_eq(&node_arc, &node_prev_arc));
    }

    #[test]
    fn test_simple_push_back_single_node_walk_forward() {
        let l = DoubleLinkedList::<i32>::new();
        l.push_back(1);

        assert_eq!(l.head.lock().unwrap().value, None);
        let mut node_arc = l.head.clone();
        assert!(node_arc.lock().unwrap().prev.as_ref().is_none());

        let mut node_next_arc = node_arc.lock().unwrap().next.as_ref().unwrap().clone();
        let mut node_prev_arc = node_next_arc
            .lock()
            .unwrap()
            .prev
            .clone()
            .unwrap()
            .upgrade()
            .unwrap();
        assert_eq!(Some(1), node_next_arc.lock().unwrap().value);
        assert!(Arc::ptr_eq(&node_arc, &node_prev_arc));

        node_arc = node_next_arc;
        node_next_arc = node_arc.lock().unwrap().next.as_ref().unwrap().clone();
        node_prev_arc = node_next_arc
            .lock()
            .unwrap()
            .prev
            .clone()
            .unwrap()
            .upgrade()
            .unwrap();
        assert_eq!(None, node_next_arc.lock().unwrap().value);
        assert!(node_next_arc.lock().unwrap().next.as_ref().is_none());
        assert!(Arc::ptr_eq(&node_arc, &node_prev_arc));
    }

    #[test]
    fn test_simple_push_front_single_node_walk_backward() {
        let l = DoubleLinkedList::<i32>::new();
        l.push_front(1);

        assert_eq!(l.tail.lock().unwrap().value, None);
        let mut node_arc = l.tail.clone();
        assert!(node_arc.lock().unwrap().next.as_ref().is_none());

        let mut node_prev_arc = node_arc
            .lock()
            .unwrap()
            .prev
            .clone()
            .unwrap()
            .upgrade()
            .unwrap();
        assert!(Arc::ptr_eq(
            &node_arc,
            &node_prev_arc.lock().unwrap().next.as_ref().unwrap().clone()
        ));

        node_arc = node_prev_arc;

        assert_eq!(node_arc.lock().unwrap().value, Some(1));
        node_prev_arc = node_arc
            .lock()
            .unwrap()
            .prev
            .clone()
            .unwrap()
            .upgrade()
            .unwrap();
        assert!(Arc::ptr_eq(
            &node_arc,
            &node_prev_arc.lock().unwrap().next.as_ref().unwrap().clone()
        ));

        node_arc = node_prev_arc;
        assert_eq!(l.tail.lock().unwrap().value, None);
        assert!(Arc::ptr_eq(&node_arc, &l.head));
    }

    #[test]
    fn test_simple_push_back_single_node_walk_backward() {
        let l = DoubleLinkedList::<i32>::new();
        l.push_back(1);

        assert_eq!(l.tail.lock().unwrap().value, None);
        let mut node_arc = l.tail.clone();
        assert!(node_arc.lock().unwrap().next.as_ref().is_none());

        let mut node_prev_arc = node_arc
            .lock()
            .unwrap()
            .prev
            .clone()
            .unwrap()
            .upgrade()
            .unwrap();
        assert!(Arc::ptr_eq(
            &node_arc,
            &node_prev_arc.lock().unwrap().next.as_ref().unwrap().clone()
        ));

        node_arc = node_prev_arc;

        assert_eq!(node_arc.lock().unwrap().value, Some(1));
        node_prev_arc = node_arc
            .lock()
            .unwrap()
            .prev
            .clone()
            .unwrap()
            .upgrade()
            .unwrap();
        assert!(Arc::ptr_eq(
            &node_arc,
            &node_prev_arc.lock().unwrap().next.as_ref().unwrap().clone()
        ));

        node_arc = node_prev_arc;
        assert_eq!(l.tail.lock().unwrap().value, None);
        assert!(Arc::ptr_eq(&node_arc, &l.head));
    }

    #[test]
    fn test_simple_push_front_walk_forward() {
        let l = DoubleLinkedList::<i32>::new();
        l.push_front(1);
        l.push_front(2);
        l.push_front(3);
        assert_eq!(l.head.lock().unwrap().value, None);
        let mut node_arc = l.head.clone();
        assert_eq!(None, node_arc.lock().unwrap().value);
        for i in (1..=3).rev() {
            let next_node_arc = node_arc.lock().unwrap().next.as_ref().unwrap().clone();
            node_arc = next_node_arc;
            assert_eq!(Some(i), node_arc.lock().unwrap().value);
        }
        let next_node_arc = node_arc.lock().unwrap().next.as_ref().unwrap().clone();
        assert_eq!(None, next_node_arc.lock().unwrap().value);
    }

    /// head <- (.prev) - node - (.next) -> tail
    #[test]
    fn test_simple_push_front_backward() {
        let l = DoubleLinkedList::<i32>::new();
        l.push_front(1);
        l.push_front(2);
        l.push_front(3);
        assert_eq!(l.tail.lock().unwrap().value, None);
        let mut node_arc = l.tail.clone();
        assert_eq!(None, node_arc.lock().unwrap().value);
        for i in 1..=3 {
            let prev_node_arc = node_arc
                .lock()
                .unwrap()
                .prev
                .as_ref()
                .unwrap()
                .upgrade()
                .unwrap()
                .clone();
            node_arc = prev_node_arc;
            assert_eq!(Some(i), node_arc.lock().unwrap().value);
        }

        let prev_node_arc = node_arc
            .lock()
            .unwrap()
            .prev
            .as_ref()
            .unwrap()
            .upgrade()
            .unwrap()
            .clone();
        let value = prev_node_arc.lock().unwrap().value;
        assert_eq!(value, None);
        assert!(Arc::ptr_eq(&l.head, &prev_node_arc));
    }

    #[test]
    fn test_simple_push_back() {
        let l: DoubleLinkedList<i32> = DoubleLinkedList::new();
        l.push_back(1);
        l.push_back(2);
        l.push_back(3);
        assert_eq!(l.head.lock().unwrap().value, None);
        let mut node_arc = l.head.clone();
        assert_eq!(None, node_arc.lock().unwrap().value);
        for i in 1..=3 {
            let next_node_arc = node_arc.lock().unwrap().next.as_ref().unwrap().clone();
            assert_eq!(Some(i), next_node_arc.lock().unwrap().value);
            node_arc = next_node_arc;
        }
        let nex_node_arc = node_arc.lock().unwrap().next.as_ref().unwrap().clone();
        assert_eq!(None, nex_node_arc.lock().unwrap().value);
    }

    #[test]
    fn test_simple_push_back_backward() {
        let l = DoubleLinkedList::<i32>::new();
        l.push_back(1);
        l.push_back(2);
        l.push_back(3);
        assert_eq!(l.tail.lock().unwrap().value, None);
        let mut node_arc = l.tail.clone();
        assert_eq!(None, node_arc.lock().unwrap().value);
        for i in (1..=3).rev() {
            let prev_node_arc = node_arc
                .lock()
                .unwrap()
                .prev
                .as_ref()
                .unwrap()
                .upgrade()
                .unwrap()
                .clone();
            node_arc = prev_node_arc;
            assert_eq!(Some(i), node_arc.lock().unwrap().value);
        }

        let prev_node_arc = node_arc
            .lock()
            .unwrap()
            .prev
            .as_ref()
            .unwrap()
            .upgrade()
            .unwrap()
            .clone();
        let value = prev_node_arc.lock().unwrap().value;
        assert_eq!(value, None);
        assert!(Arc::ptr_eq(&l.head, &prev_node_arc));
    }

    #[test]
    fn test_concurrent_push_front_and_back_repeatedly() {
        let mut handles = vec![];
        const NUM_RUNS: usize = 1_000;
        let barrier = Arc::new(Barrier::new(NUM_RUNS));
        for i in 0..NUM_RUNS {
            let barrier_clone = Arc::clone(&barrier);
            handles.push(thread::spawn(move || {
                barrier_clone.wait();
                test_concurrent_push_front_and_back();
                println!("run: {} finished", i);
            }));
        }

        for handle in handles.into_iter() {
            handle.join().expect("no panic should happen");
        }
    }

    #[test]
    fn test_concurrent_push_front_and_back() {
        const NUM_FRONT_THREADS: usize = 4;
        const NUM_BACK_THREADS: usize = 4;

        // small num as in push_front push_back only issue with initial,
        // 0 sized list when sentinels point at each other
        const ITEMS_PER_THREAD: usize = 2;
        const TOTAL_THREADS: usize = NUM_BACK_THREADS + NUM_BACK_THREADS;
        const TOTAL_EXPECTED_ITEMS: usize = TOTAL_THREADS * ITEMS_PER_THREAD;

        let list = Arc::new(DoubleLinkedList::<String>::new());
        let barrier = Arc::new(Barrier::new(TOTAL_THREADS));
        let mut handles: Vec<JoinHandle<()>> = vec![];

        for thread_idx in 0..NUM_FRONT_THREADS {
            let list_clone = Arc::clone(&list);
            let barrier_clone = Arc::clone(&barrier);

            handles.push(std::thread::spawn(move || {
                // wait to start until all threads are aligned at start line
                barrier_clone.wait();

                for i in 0..ITEMS_PER_THREAD {
                    let val = format!("front_t{}_i{}", thread_idx, i);
                    list_clone.push_front(val);
                }
            }))
        }

        for thread_idx in 0..NUM_BACK_THREADS {
            let list_clone = Arc::clone(&list);
            let barrier_clone = Arc::clone(&barrier);

            handles.push(std::thread::spawn(move || {
                // wait to start until all threads are aligned at start line
                barrier_clone.wait();

                for i in 0..ITEMS_PER_THREAD {
                    let val = format!("back_t{}_i{}", thread_idx, i);
                    list_clone.push_back(val);
                }
            }))
        }

        for handle in handles {
            handle.join().expect("panic or deadlock...");
        }

        let mut collected_items: Vec<String> = Vec::new();
        let mut current_arc = {
            let head_guard = list.head.lock().unwrap();
            head_guard.next.clone().unwrap()
        };

        loop {
            let next_arc = {
                let node_guard = current_arc.lock().unwrap();
                if let Some(ref value) = node_guard.value {
                    collected_items.push(value.clone());
                }

                // !!! node_guard.next.as_ref() {
                // explore here why node_guard.next.as_ref(): Link<String> -> &Option<&Arc<Mutex<Node<String>>>
                // why is this unpacking Type unpacking happening here
                match node_guard.next.as_ref() {
                    Some(next) => next.clone(),
                    None => break,
                }
            };
            current_arc = next_arc;
        }

        // checking invariants
        assert_eq!(
            collected_items.len(),
            TOTAL_EXPECTED_ITEMS,
            "total items in list does not match expected"
        );

        // what's stored inside - refs or values and are duplicates eliminated by value eq or by pointer equality?
        // what part of rust is responsible for it?
        let unique_items: HashSet<&String> = collected_items.iter().collect();
        assert_eq!(
            unique_items.len(),
            TOTAL_EXPECTED_ITEMS,
            "missing or duplicated elements"
        );
    }

    #[test]
    fn test_pop_front_pop_back_when_list_is_empty() {
        let mut l = DoubleLinkedList::<i32>::new();
        assert_eq!(l.pop_front(), None);
        assert_eq!(l.pop_back(), None);
        let mut l = DoubleLinkedList::<i32>::new();
        assert_eq!(l.pop_back(), None);
        assert_eq!(l.pop_front(), None);
    }

    #[test]
    fn test_pop_front() {
        let mut l = DoubleLinkedList::new();
        l.push_front(1);
        let val = l.pop_front();
        assert_eq!(val, Some(1));
        let val = l.pop_front();
        assert_eq!(val, None);
        test_initial_invariant();
    }

    #[test]
    fn test_pop_back() {
        let mut l = DoubleLinkedList::new();
        l.push_front(1);
        let val = l.pop_back();
        assert_eq!(val, Some(1));
        let val = l.pop_back();
        assert_eq!(val, None);
        test_initial_invariant();
    }

    #[test]
    fn test_push_pop_ops() {
        let mut l = DoubleLinkedList::<i32>::new();
        l.push_front(2);
        l.push_front(1);
        l.push_back(3);
        // l: [1,2,3]
        assert_eq!(l.pop_front(), Some(1));
        // l: [2,3]
        l.push_front(5);
        l.push_front(4);
        // l: [4,5,2,3]
        assert_eq!(l.pop_back(), Some(3));
        // l: [4,5,2]
        assert_eq!(l.pop_front(), Some(4));
        l.push_front(1);
        // l: [1,5,2]
        assert_eq!(l.pop_front(), Some(1));
        // l: [5,2]
        assert_eq!(l.pop_back(), Some(2));
        // l: [5]
        l.push_back(1);
        // l: [5,1]
        assert_eq!(l.pop_back(), Some(1));
        assert_eq!(l.pop_back(), Some(5));
        assert_eq!(l.pop_back(), None);
        assert_eq!(l.pop_front(), None);
        l.push_back(1);
        // l: [1]
        assert_eq!(l.pop_front(), Some(1));
        assert_eq!(l.pop_front(), None);
        assert_eq!(l.pop_back(), None);
        assert_eq!(l.pop_front(), None);
    }

    #[test]
    fn test_stack_overflow_if_custom_drop_is_required() {
        {
            let mut list = DoubleLinkedList::new();
            let huge_array_size = 16 * 1024 * 1024;
            for i in 0..huge_array_size {
                list.push_front(i);
            }
            assert_eq!(list.pop_front(), Some(huge_array_size - 1));
        }
    }
}

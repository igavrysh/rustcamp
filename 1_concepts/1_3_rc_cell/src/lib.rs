use std::sync::{Arc, RwLock};

/// Write a `GlobalStack<T>` collection which represents a trivial unsized [stack] (may grow infinitely) and has the following semantics:
/// - can be mutated through multiple shared references (`&GlobalStack<T>`);
/// - cloning doesn't clone data, but only produces a pointer, so multiple owners mutate the same data.
///
/// Implement tests for `GlobalStack<T>`.

pub struct GlobalStack<T> {
    data: Arc<RwLock<Vec<T>>>
}

impl<T> GlobalStack<T> {
    pub fn new() -> GlobalStack<T> {
        GlobalStack {
            data: Arc::new(RwLock::new(Vec::new()))
        }
    }

    pub fn size(&self) -> usize {
        self.data.read().unwrap().len()
    }

    pub fn push(&self, item: T) {
        self.data.write().unwrap().push(item);
    }

    pub fn pop(&self) -> Option<T> {
        self.data.write().unwrap().pop()
    }

    /// `mapped_lock_guards` is unstable [E0658], hence just version with closure
    /// ```rust, ignore
    /// #![feature(mapped_lock_guards)]
    /// use std::ops::Deref;
    /// use std::sync::MappedRwLockReadGuard;
    ///
    /// fn top_ref(&self) -> Option<Box<dyn Deref<Target = T> + '_>> {
    ///     let guard: RwLockReadGuard<Vec<T>> = self.data.read().ok()?;
    ///
    ///     if guard.is_empty() {
    ///         None
    ///     } else {
    ///         let mapped: MappedRwLockReadGuard<'_, T> = RwLockReadGuard::map(guard, |vec| vec.last().unwrap());
    ///         Some(Box::new(mapped))
    ///     }
    /// }
    /// ```
    pub fn top_apply<R>(&self, f: impl FnOnce(&T) -> R) -> Option<R> {
        let guard = self.data.read().ok()?;
        guard.last().map(f)
    }
}

impl<T: Copy> GlobalStack<T> {
    pub fn top(&self) -> Option<T> {
        self.data.read().unwrap().last().copied()
    }
}

impl<T> Clone for GlobalStack<T> {
    fn clone(&self) -> GlobalStack<T> {
        GlobalStack {
            data: Arc::clone(&self.data)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::thread;
    use super::*;

    #[test]
    fn test_new_stack_is_empty() {
        let stack = GlobalStack::<i32>::new();
        assert_eq!(stack.size(), 0);
        assert!(stack.top().is_none());
        assert!(stack.pop().is_none());
    }

    #[test]
    fn test_push_and_pop_lifo() {
        let stack = GlobalStack::new();
        stack.push(10);
        stack.push(20);
        stack.push(30);

        assert_eq!(stack.size(), 3);
        assert_eq!(stack.pop(), Some(30));
        assert_eq!(stack.pop(), Some(20));
        assert_eq!(stack.size(), 1);
        assert_eq!(stack.pop(), Some(10));
        assert_eq!(stack.pop(), None);
        assert_eq!(stack.size(), 0);
    }

    #[test]
    fn test_top_in_concurrent() {
        let stack = Arc::new(GlobalStack::new());
        stack.push(0);
        stack.push(1);

        let mut handles = vec![];
        for _ in 0..8 {
            let stack_clone = Arc::clone(&stack);
            handles.push(thread::spawn(move || {
                let value = stack_clone.top().unwrap();
                assert_eq!(value, 1);
            }));
        }

        for handle in handles {
            handle.join().unwrap();
        }
    }

    #[test]
    fn test_top_with_closure() {
        let stack = GlobalStack::new();
        stack.push("foobar".to_string());

        let len = stack.top_apply(|val| val.len());
        assert_eq!(len, Some(6));
        assert_eq!(stack.size(), 1);
        assert_eq!(stack.pop(), Some("foobar".to_string()));
    }

    #[test]
    fn test_concurrent_pushes() {
        let stack = Arc::new(GlobalStack::new());
        let threads_count = 10;
        let items_per_thread = 100;
        let mut handles = vec![];

        for t in 0..threads_count {
            let stack_clone = Arc::clone(&stack);
            handles.push(thread::spawn(move || {
                for i in 0..items_per_thread {
                    stack_clone.push(t * items_per_thread + i);
                }
            }));
        }

        for handle in handles {
            handle.join().unwrap();
        }

        assert_eq!(stack.size(), threads_count * items_per_thread);
        let mut expected_vals = HashSet::new();
        for i in 0..threads_count * items_per_thread {
            expected_vals.insert(i);
        }

        while stack.size() > 0 {
            match stack.pop() {
                Some(val) => {
                    if !expected_vals.contains(&val) {
                        panic!("stack should include val: {}", val);
                    }

                    expected_vals.remove(&val);
                },
                None => {
                    panic!("pop() returned None");
                }
            }
        }

        assert_eq!(expected_vals.len(), 0);
    }

    #[test]
    fn test_concurrent_readers_during_push() {
        let stack = Arc::new(GlobalStack::new());
        stack.push(42);

        let stack_clone = Arc::clone(&stack);
        let reader_handle = thread::spawn(move || {
            for _ in 0..100 {
                let read_val = stack_clone.top_apply(|v| *v);
                if let Some(val) = read_val {
                    assert!(val == 42 || val == 24);
                }
            }
        });

        stack.push(24);
        reader_handle.join().unwrap();
    }

    #[test]
    fn test_concurrent_push_and_pop() {
        let stack = Arc::new(GlobalStack::new());
        let num_producers = 4;
        let num_consumers = 4;
        let items_per_producer = 250;

        let mut handles = vec![];

        for p in 0..num_producers {
            let stack_clone = Arc::clone(&stack);
            handles.push(thread::spawn(move || {
                for i in 0..items_per_producer {
                    stack_clone.push(p * items_per_producer + i);
                }
            }));
        }

        for _ in 0..num_consumers {
            let stack_clone = Arc::clone(&stack);
            handles.push(thread::spawn(move || {
                let mut popped_count = 0;

                while popped_count < items_per_producer {
                    if stack_clone.pop().is_some() {
                        popped_count += 1;
                    } else {
                        thread::yield_now();
                    }
                }
            }))
        }

        for handle in handles {
            handle.join().unwrap();
        }

        let total_pushed = num_producers * items_per_producer;
        let total_popped = num_consumers * items_per_producer;
        assert_eq!(stack.size(), total_pushed - total_popped);
    }
}
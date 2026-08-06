use std::pin::Pin;
use std::rc::Rc;
use crate::MutMeSomehow;

/// 1. Implement the `SayHi` and  ✅ `MutMeSomehow` traits **for the following types**:
/// `Box<T>`, `Rc<T>`, `Vec<T>`, `String`, `&[u8]`, `T`
/// Solution: `Box<T>`, `Rc<T>`, `Vec<T>`, `String`, `&[u8]`, `T`
///

/// Box<T> implements Unpin unconditionally on T
/// ref https://doc.rust-lang.org/std/boxed/struct.Box.html#impl-Unpin-for-Box%3CT,+A%3E
impl<T: Default> MutMeSomehow for Box<T> {
    fn mut_me_somehow(self: Pin<&mut Self>) {
        let t = self.get_mut();
        *t = Default::default();
    }
}

/// Rc<T> is the same as Box<T>, implements Unpin uncond on T
/// ref: https://doc.rust-lang.org/std/rc/struct.Rc.html#impl-Unpin-for-Rc%3CT,+A%3E
impl<T: Default> MutMeSomehow for Rc<T> {
    fn mut_me_somehow(self: Pin<&mut Self>) {
        let t = self.get_mut();
        *t = Default::default();
    }
}

/// how to do the same without Clone? - e.g. just in place replace of elem @0 in vec with
/// Default T value?
/// imho: it's impossible under general T: Default (e.g. no Unpin explicit statements) + no unsafe blocks
/// Vec<T> is Unpin iif T in Unpin
/// ref: https://doc.rust-lang.org/std/vec/struct.Vec.html#impl-Unpin-for-Vec%3CT,+A%3E
/// hence it's impossible to do in place
///
impl<T: Clone + Default> MutMeSomehow for Vec<T> {
    fn mut_me_somehow(mut self: Pin<&mut Self>) {
        let mut t = self.clone();
        if t.len() > 0 {
            t[0] = Default::default();
        }
        self.set(t);
    }
}

// or just directly, add req for Unpin for T... (doc tests ->  spent 1 hour of my life 🫩 and still
// did not manage to make you work
//
// impl<T: Unpin + Default> MutMeSomehow for Vec<T> {
//     fn mut_me_somehow(self: Pin<&mut Self>) {
//         let t = self.get_mut();
//         t[0] = Default::default();
//     }
// }
//

/// String is a Vec<u8> and u8 has Unpin autotrait:
/// u8 is Unpin ➡️ Vec<u8> is Unpin (for Vec<T> to be Unpin, its T should be Unpin ➡️ I can call get_mut()
/// so there is no self-ref pointers, moving String is just copy those three values on stack to different
/// place on stack - so it's safe. So complier implements autotrait Unpin for String
/// Vec<T> is Unpin iif T in Unpin, T=u8 for String
///ref: https://doc.rust-lang.org/std/vec/struct.Vec.html#impl-Unpin-for-Vec%3CT,+A%3E
impl MutMeSomehow for String {
    fn mut_me_somehow(self: Pin<&mut Self>) {
        let t = self.get_mut();
        t.push_str("foobar");
    }
}

/// its seems its minimal case
/// doing `impl MutMeSomehow for &[u8]` gives more flexibility that it should for mutating data
/// inside slice
impl MutMeSomehow for [u8] {
    fn mut_me_somehow(self: Pin<&mut Self>) {
        let t: &mut [u8] = self.get_mut();
        if t.len() > 0 {
            t[0] = 0;
        }
    }
}

// what is the use case for this - does not make any sense...
impl MutMeSomehow for &mut [u8] {
    fn mut_me_somehow(self: Pin<&mut Self>) {
        // no... cannot mutate with t[0] even though the slice itself is mutable - probably feature of Rust
        // let t: & &mut [u8] = self.as_ref().get_ref();
        let t: &mut [u8] = *self.get_mut();
        if t.len() > 0 {
            t[0] = 0;
        }
    }
}
#[cfg(test)]
mod tests {
    use std::pin::pin;
    use super::*;
    #[test]
    fn test_mut_me_somehow_for_slice() {
        let mut data: [u8; 4] = [1, 2, 3, 4];
        let slice: &mut [u8] = &mut data[..];
        let mut pinned = Pin::new(slice);

        pinned.as_mut().mut_me_somehow();

        assert_eq!(data, [0, 2, 3, 4]);
    }

    #[test]
    fn test_mut_me_somehow_for_slice_with_zero_length() {
        let mut data = [];
        let slice: &mut [u8] = &mut data[..];
        let pinned = Pin::new(slice);
        // move happens here
        pinned.mut_me_somehow();
        assert_eq!(data, []);
    }

    #[test]
    fn test_mut_me_somehow_for_slice_2() {
        let mut data: [u8; 3] = [42, 42, 42];
        let slice: &mut [u8] = &mut data[..];
        let mut pinned: Pin<&mut [u8]> = Pin::new(slice);
        // Reborrowing does not trigger automatically here... pinned without as_mut() is moved inside
        pinned.as_mut().mut_me_somehow();
        // this still looks like magic... hope one day I can understand why it works...
        // why metadata of slice is not lost doing all those ops?
        // `let t: [u8] = *pinned;` - cannot be executed only with & together
        assert_eq!(&*pinned.as_mut(), &mut [0, 42, 42]);
    }

    #[test]
    fn test_mut_me_somehow_for_ref_to_slice() {
        let mut data: [u8; 3] = [42, 42, 42];
        let mut data_cloned = data;
        data_cloned[0] = 0;
        let slice: &mut [u8] = &mut data[..];
        // double ref looks wrong to me, use case is unclear
        let mut pinned: Pin<&mut &mut [u8]> = pin!(slice);
        // still... why rust cannot figure this out internally like it does for vec

        pinned.as_mut().mut_me_somehow();
        assert_eq!(&*pinned, &data_cloned);
    }
}
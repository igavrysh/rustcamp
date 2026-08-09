use rand::rngs::ThreadRng;
use rand::{Rng, RngExt};
use std::cell::RefCell;
use std::ops::{Deref, DerefMut};

#[derive(Debug)]
pub struct Random<'a, T: ?Sized, R = ThreadRng> {
    items: [&'a mut T; 3],
    rng: RefCell<R>,
}

impl<'a, T: ?Sized, R: Rng> Random<'a, T, R> {
    pub fn new(items: [&'a mut T; 3], rng: R) -> Self {
        Random {
            items,
            rng: RefCell::new(rng),
        }
    }

    fn random_index(&self) -> usize {
        self.rng.borrow_mut().random_range(0..=3)
    }
}

impl<'a, T: ?Sized, R: Rng> Deref for Random<'a, T, R> {
    type Target = T;

    fn deref(&self) -> &T {
        self.items[self.random_index()]
    }
}

impl<'a, T: ?Sized, R: Rng> DerefMut for Random<'a, T, R> {
    fn deref_mut(&mut self) -> &mut T {
        self.items[self.random_index()]
    }
}

impl<'a, T: ?Sized, R: Rng> AsRef<T> for Random<'a, T, R> {
    fn as_ref(&self) -> &T {
        self.items[self.random_index()]
    }
}

impl<'a, T: ?Sized, R: Rng> AsMut<T> for Random<'a, T, R> {
    fn as_mut(&mut self) -> &mut T {
        self.items[self.random_index()]
    }
}

#[derive(Debug)]
pub struct RandomOwned<T: ?Sized, R = ThreadRng> {
    items: [Box<T>; 3],
    rng: RefCell<R>,
}

impl<T: ?Sized> RandomOwned<T, ThreadRng> {
    pub fn new(items: [Box<T>; 3]) -> Self {
        Self {
            items,
            rng: RefCell::new(rand::rng()),
        }
    }
}

impl<T: ?Sized, R: Rng> RandomOwned<T, R> {
    pub fn with_rng(items: [Box<T>; 3], rng: R) -> Self {
        Self {
            items,
            rng: RefCell::new(rng),
        }
    }

    fn random_index(&self) -> usize {
        self.rng.borrow_mut().random_range(0..=2)
    }
}

impl<T: ?Sized, R: Rng> Deref for RandomOwned<T, R> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.items[self.random_index()].as_ref()
    }
}

impl<T: ?Sized, R: Rng> AsRef<T> for RandomOwned<T, R> {
    fn as_ref(&self) -> &T {
        self.items[self.random_index()].as_ref()
    }
}

impl<T: ?Sized, R: Rng> DerefMut for RandomOwned<T, R> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.items[self.random_index()].as_mut()
    }
}

impl<T: ?Sized, R: Rng> AsMut<T> for RandomOwned<T, R> {
    fn as_mut(&mut self) -> &mut T {
        self.items[self.random_index()].as_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    use std::mem::{replace, swap};

    #[test]
    pub fn test_green_path() {
        let rng = StdRng::seed_from_u64(42);
        let abc = RandomOwned::with_rng([Box::new("A"), Box::new("B"), Box::new("C")], rng);

        let first: &str = abc.as_ref();
        let second: &str = abc.as_ref();
        let third: &str = abc.as_ref();
        let fourth: &str = abc.as_ref();
        let fifth: &str = abc.as_ref();

        assert_eq!("A", first);
        assert_eq!("B", second);
        assert_eq!("A", third);
        assert_eq!("B", fourth);
        assert_eq!("C", fifth);
    }

    #[test]
    pub fn test_green_path_as_mut() {
        let rng = StdRng::seed_from_u64(101);
        let mut abc = RandomOwned::with_rng(
            [
                Box::new(String::from("A")),
                Box::new(String::from("B")),
                Box::new(String::from("C")),
            ],
            rng,
        );

        let first = abc.as_mut();
        first.clear();
        first.push_str("X");

        let second = abc.as_mut();
        *second = String::from("Y");

        let third = abc.as_mut();
        let mut text = "Z".into();
        swap(third, &mut text);

        let fourth = abc.as_mut();
        let text = "4th".into();
        _ = replace(fourth, text);

        assert_eq!("Z", abc.as_ref());
        assert_eq!("4th", abc.as_ref());
        assert_eq!("Z", abc.as_ref());
        assert_eq!("Z", abc.as_ref());
        assert_eq!("Y", abc.as_ref());
    }
}

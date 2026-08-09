use rand::rand_core::Rng;
use rand::rngs::SmallRng;
use rand::{rng, RngExt, SeedableRng};
use std::cell::RefCell;
use std::marker::PhantomData;

pub trait FactsForType {
    const FACTS: &'static [&'static str];
}

pub struct Fact<T> {
    rng: RefCell<Box<dyn Rng>>,
    _phantom_data: PhantomData<T>,
}

impl<T> Fact<T> {
    pub fn new() -> Self {
        Self {
            rng: RefCell::new(Box::new(rng())),
            _phantom_data: PhantomData,
        }
    }

    pub fn with_seed(seed: u64) -> Self {
        Self {
            rng: RefCell::new(Box::new(SmallRng::seed_from_u64(seed))),
            _phantom_data: PhantomData,
        }
    }
}

impl<T: FactsForType> Fact<T> {
    pub fn fact(&self) -> &'static str {
        match self.random_index() {
            Some(idx) => T::FACTS[idx],
            None => "no facts found for current type",
        }
    }

    pub fn random_index(&self) -> Option<usize> {
        let len = T::FACTS.len();
        if len == 0 {
            return None;
        }

        Some(self.rng.borrow_mut().random_range(0..len))
    }
}

// helper trait for types without FactsForType
pub trait NoFactsFallback {
    fn fact(&self) -> &'static str;
}

impl<T> NoFactsFallback for Fact<T> {
    fn fact(&self) -> &'static str {
        "No facts found for current type."
    }
}

impl<T> FactsForType for Vec<T> {
    const FACTS: &'static [&'static str] = &[
        "Fact about Vec: Vec is heap-allocated.",
        "Fact about Vec: Vec may re-allocate on growing.",
    ];
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn test_fac_works_for_vec() {
        let f: Fact<Vec<Rc<i32>>> = Fact::new();
        _ = f.fact();
        assert_ne!(f.fact(), "No facts found for current type.");
        assert!(f.fact().starts_with("Fact about Vec:"));
    }

    #[test]
    fn test_fact_works_for_vec_t_when_using_seed() {
        let f: Fact<Vec<i32>> = Fact::with_seed(1);
        assert_eq!(f.fact(), "Fact about Vec: Vec may re-allocate on growing.");
        assert_eq!(f.fact(), "Fact about Vec: Vec may re-allocate on growing.");
        assert_eq!(f.fact(), "Fact about Vec: Vec is heap-allocated.");
        assert_eq!(f.fact(), "Fact about Vec: Vec may re-allocate on growing.");
    }

    #[test]
    fn test_fact_works_for_not_implemented_facts_for_type() {
        let f: Fact<i32> = Fact::new();
        assert_eq!(f.fact(), "No facts found for current type.");
    }
}
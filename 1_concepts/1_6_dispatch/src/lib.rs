use std::borrow::Cow;
use std::fmt::Display;
use thiserror::Error;
use crate::UserRepoError::{AlreadyExists, NotFound};

pub trait Storage<K, V> {
    fn set(&mut self, key: K, val: V);
    fn get(&self, key: &K) -> Option<&V>;
    fn remove(&mut self, key: &K) -> Option<V>;
}

#[derive(Debug, Error)]
pub enum UserRepoError {
    #[error("user with id {0} was not found")]
    NotFound(u64),

    #[error("user with id {0} already exists")]
    AlreadyExists(u64),
}

#[derive(Debug, Clone)]
pub struct User {
    pub id: u64,
    pub email: Cow<'static, str>,
    pub activated: bool,
}

impl Display for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, r"User{{id:{},activated:{}}}", self.id, self.activated)
    }
}

pub trait IUserRepository {
    fn get(&self, key: &u64) -> Option<&User>;
    fn add(&mut self, user: User) -> Result<(), UserRepoError>;
    fn update(&mut self, user: User) -> Result<User, UserRepoError>;
    fn remove(&mut self, key: &u64) -> Result<User, UserRepoError>;
}

pub struct UserRepository<S> {
    storage: S,
}

impl<S> UserRepository<S> {
    pub fn new(storage: S) -> Self {
        Self { storage }
    }
}

impl<S: Storage<u64, User>> IUserRepository for UserRepository<S> {

    fn get(&self, key: &u64) -> Option<&User> {
        self.storage.get(key)
    }

    fn add(&mut self, user: User) -> Result<(), UserRepoError> {
        if self.get(&user.id).is_some() {
            return Err(AlreadyExists(user.id))
        }

        self.storage.set(user.id, user);

        Ok(())
    }

    fn update<'a>(&mut self, user: User) -> Result<User, UserRepoError> {
        if !self.get(&user.id).is_none() {
            return Err(NotFound(user.id));
        }

        self.storage.set(user.id, user.clone());

        Ok(user)
    }

    fn remove(&mut self, key: &u64) -> Result<User, UserRepoError> {
        self.storage.remove(key).ok_or(NotFound(*key))
    }
}

type DynamicUserRepository = UserRepository<Box<dyn Storage<u64, User>>>;

type StaticUserRepository<S> = UserRepository<S>;

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::hash::Hash;
    use super::*;

    struct MyHashMapStorage<K: Eq + Hash, V> {
        m: HashMap<K, V>,
    }

    impl<K, V> MyHashMapStorage<K, V>
    where K: Eq + Hash{
        pub fn new() -> Self {
            Self {
                m: HashMap::new(),
            }
        }
    }

    impl<K, V> Storage<K, V> for MyHashMapStorage<K, V>
    where K: Eq + Hash {
        fn set(&mut self, key: K, val: V) {
            self.m.insert(key, val);
        }

        fn get(&self, key: &K) -> Option<&V> {
            self.m.get(key)
        }

        fn remove(&mut self, key: &K) -> Option<V> {
            self.m.remove(key)
        }
    }

    struct MyVecStorage<K: PartialEq, V> {
        a: Vec<(K, V)>,
    }

    impl<K, V> MyVecStorage<K, V>
    where K: PartialEq {
        pub fn new() -> Self {
            Self {
                a: vec![]
            }
        }

        fn idx(&self, key: &K) -> Option<usize> {
            self.a.iter().position(|(k, _)| k == key)
        }
    }

    impl<K, V> Storage<K, V> for MyVecStorage<K, V>
    where K: PartialEq {
        fn set(&mut self, key: K, val: V) {
            match self.idx(&key) {
                Some(idx) => self.a[idx] = (key, val),
                None => self.a.push((key, val)),
            }
        }

        fn get(&self, key: &K) -> Option<&V> {
            let idx = self.idx(key)?;
            Some(&self.a[idx].1)
        }

        fn remove(&mut self, key: &K) -> Option<V> {
            let idx = self.idx(key)?;
            Some(self.a.remove(idx).1)
        }
    }
    #[test]
    pub fn test_static() {
        let user1 = User{id: 1, email: Cow::Borrowed("ievgen.gavrysh@gmail.com"), activated: false};
        let user2 = User{id: 2, email: Cow::Borrowed("zhenya.ga@gmail.com"), activated: true};
        let mut static_repo = StaticUserRepository::new(MyVecStorage::new());
        let res = static_repo.add(user1);
        assert!(res.is_ok());
        let res = static_repo.add(user2.clone());
        assert!(res.is_ok());
        let res = static_repo.add(user2);
        assert!(res.is_err());
    }

    #[test]
    pub fn test_dynamic() {
        let mut dyn_repos: Vec<Box<dyn IUserRepository>> = Vec::new();

        let user1 = User{id: 1, email: Cow::Borrowed("ievgen.gavrysh@gmail.com"), activated: false};
        let user2 = User{id: 2, email: Cow::Borrowed("zhenya.ga@gmail.com"), activated: true};

        let mut storages: Vec<Box<dyn Storage<u64, User>>> = vec![];
        storages.push(Box::new(MyHashMapStorage::new()));
        storages.push(Box::new(MyVecStorage::new()));

        let mut repos = vec![];
        while storages.len() > 0 {
            let s = storages.pop().unwrap();
            repos.push(Box::new(DynamicUserRepository::new(s)))
        }

        for repo in dyn_repos.iter_mut() {
            let res = repo.add(user1.clone());
            assert!(res.is_ok());
            let res = repo.add(user2.clone());
            assert!(res.is_ok());
            let res = repo.add(user2.clone());
            assert!(res.is_err());
            let res = repo.get(&1);
            assert!(res.is_some());
            let res = res.unwrap();
            assert_eq!(res.email, "ievgen.gavrysh@gmail.com");
        }
    }
}

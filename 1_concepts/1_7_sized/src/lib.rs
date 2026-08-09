use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::hash::Hash;
use thiserror::Error;
use crate::UserError::{AlreadyExists, NotFound};

pub trait Command {}

pub struct CreateUser {
    user: User,
}

#[derive(Debug, Error)]
pub enum UserError {
    #[error("user with id {0} was not found")]
    NotFound(u64),

    #[error("user with id {0} already exists")]
    AlreadyExists(u64),
}

impl Command for CreateUser {}

pub trait CommandHandler<C: Command> {
    type Context: ?Sized;
    type Result;

    fn handle_command(&self, cmd: &C, ctx: &mut Self::Context) -> Self::Result;
}

impl CommandHandler<CreateUser> for User {
    type Context = dyn UserRepository;
    type Result = Result<(), UserError>;

    fn handle_command(&self, cmd: &CreateUser, user_repo: &mut Self::Context) -> Self::Result {
        // Here we operate with the `UserRepository`
        // via its trait object `&dyn UserRepository`
        user_repo.add(cmd.user.clone()).map(drop)
    }
}

pub trait Storage<K, V> {
    fn set(&mut self, key: K, val: V);
    fn get(&self, key: &K) -> Option<&V>;
    fn remove(&mut self, key: &K) -> Option<V>;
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

pub trait UserRepository {
    fn get(&self, key: &u64) -> Option<&User>;
    fn add(&mut self, user: User) -> Result<(), UserError>;
    fn update(&mut self, user: User) -> Result<User, UserError>;
    fn remove(&mut self, key: &u64) -> Result<User, UserError>;
}

pub struct DynamicUserRepository {
    storage: Box<dyn Storage<u64, User>>,
}

impl UserRepository for DynamicUserRepository {
    fn get(&self, key: &u64) -> Option<&User> {
        self.storage.get(key)
    }

    fn add(&mut self, user: User) -> Result<(), UserError> {
        if self.get(&user.id).is_some() {
            return Err(AlreadyExists(user.id))
        }

        self.storage.set(user.id, user);

        Ok(())
    }

    fn update<'a>(&mut self, user: User) -> Result<User, UserError> {
        if !self.get(&user.id).is_none() {
            return Err(NotFound(user.id));
        }

        self.storage.set(user.id, user.clone());

        Ok(user)
    }

    fn remove(&mut self, key: &u64) -> Result<User, UserError> {
        self.storage.remove(key).ok_or(NotFound(*key))
    }
}

pub struct MyHashMapStorage<K: Eq + Hash, V> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_user(id: u64) -> User {
        User {
            id,
            email: Cow::Owned(format!("ievgen.gavrysh{0}@gmail.com", id)),
            activated: true
        }
    }

    fn setup_repo() -> DynamicUserRepository {
        DynamicUserRepository {
            storage: Box::new(MyHashMapStorage::new()) as Box<dyn Storage<u64, User>>
        }
    }

    #[test]
    fn test_user_repo_add_and_get() {
        let mut repo = setup_repo();
        let user = sample_user(36);

        assert!(repo.add(user.clone()).is_ok());
        assert!(repo.get(&36).is_some());
        assert_eq!(repo.get(&36).unwrap().email, "ievgen.gavrysh36@gmail.com");
    }

    #[test]
    fn test_create_user_command_handler() {
        let mut repo = setup_repo();
        let handler = sample_user(0);
        let cmd = CreateUser {
            user: sample_user(10_000_000),
        };

        let trait_repo_obj: &mut dyn UserRepository = &mut repo;
        let result = handler.handle_command(&cmd, trait_repo_obj);

        assert!(result.is_ok());
        // obviously, my banking account
        assert!(repo.get(&10_000_000).unwrap().activated);
        assert_eq!(repo.get(&10_000_000).unwrap().email, "ievgen.gavrysh10000000@gmail.com");
    }
}

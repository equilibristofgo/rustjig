pub mod domain {
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct User {
        pub id: u64,
        pub email: String,
    }

    pub trait UserRepository {
        fn find_by_id(&self, id: u64) -> Option<User>;
    }
}

pub mod service {
    use super::domain::{User, UserRepository};

    pub struct UserService<R: UserRepository> {
        repo: R,
    }

    impl<R: UserRepository> UserService<R> {
        pub fn new(repo: R) -> Self {
            Self { repo }
        }

        pub fn get_user(&self, id: u64) -> Option<User> {
            self.repo.find_by_id(id)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::domain::{User, UserRepository};
    use super::service::UserService;

    struct InMemoryRepo;

    impl UserRepository for InMemoryRepo {
        fn find_by_id(&self, id: u64) -> Option<User> {
            if id == 1 {
                Some(User {
                    id: 1,
                    email: "ada@example.org".to_string(),
                })
            } else {
                None
            }
        }
    }

    #[test]
    fn finds_existing_user() {
        let svc = UserService::new(InMemoryRepo);
        assert!(svc.get_user(1).is_some());
        assert!(svc.get_user(2).is_none());
    }
}

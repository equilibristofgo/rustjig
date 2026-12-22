#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub done: bool,
}

impl Task {
    pub fn new(id: u64, title: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            done: false,
        }
    }

    pub fn complete(&mut self) {
        self.done = true;
    }
}

#[cfg(test)]
mod tests {
    use super::Task;

    #[test]
    fn task_lifecycle() {
        let mut t = Task::new(1, "Ship rustjig MVP");
        assert!(!t.done);
        t.complete();
        assert!(t.done);
    }
}

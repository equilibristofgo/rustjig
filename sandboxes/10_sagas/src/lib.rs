#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SagaState {
    Started,
    Reserved,
    Paid,
    Completed,
    Compensated,
}

pub fn transition(state: SagaState, event: &str) -> SagaState {
    match (state, event) {
        (SagaState::Started, "reserve") => SagaState::Reserved,
        (SagaState::Reserved, "pay") => SagaState::Paid,
        (SagaState::Paid, "complete") => SagaState::Completed,
        (_, "fail") => SagaState::Compensated,
        (other, _) => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path_and_compensation() {
        let s = transition(SagaState::Started, "reserve");
        let s = transition(s, "pay");
        let s = transition(s, "complete");
        assert_eq!(s, SagaState::Completed);

        let failed = transition(SagaState::Reserved, "fail");
        assert_eq!(failed, SagaState::Compensated);
    }
}

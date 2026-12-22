#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Species {
    Dog,
    Cat,
    Bird,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Visit {
    pub pet_name: String,
    pub species: Species,
    pub fee_cents: u64,
}

pub fn visit_fee(species: &Species) -> u64 {
    match species {
        Species::Dog => 5000,
        Species::Cat => 4500,
        Species::Bird => 3500,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_species_fee() {
        assert_eq!(visit_fee(&Species::Dog), 5000);
        assert_eq!(visit_fee(&Species::Cat), 4500);
        assert_eq!(visit_fee(&Species::Bird), 3500);
    }
}

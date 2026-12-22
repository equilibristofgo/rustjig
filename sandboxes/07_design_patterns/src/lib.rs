pub trait PricingStrategy {
    fn apply(&self, cents: u64) -> u64;
}

pub struct NoDiscount;
impl PricingStrategy for NoDiscount {
    fn apply(&self, cents: u64) -> u64 {
        cents
    }
}

pub struct PercentDiscount {
    pub percent: u64,
}
impl PricingStrategy for PercentDiscount {
    fn apply(&self, cents: u64) -> u64 {
        let p = self.percent.min(100);
        cents.saturating_sub(cents * p / 100)
    }
}

pub fn checkout(cents: u64, strategy: &dyn PricingStrategy) -> u64 {
    strategy.apply(cents)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_strategy() {
        assert_eq!(checkout(1000, &NoDiscount), 1000);
        assert_eq!(checkout(1000, &PercentDiscount { percent: 20 }), 800);
    }
}

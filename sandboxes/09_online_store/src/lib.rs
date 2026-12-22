#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineItem {
    pub sku: String,
    pub unit_cents: u64,
    pub qty: u64,
}

#[derive(Debug, Default)]
pub struct Cart {
    items: Vec<LineItem>,
}

impl Cart {
    pub fn add(&mut self, item: LineItem) {
        self.items.push(item);
    }

    pub fn total_cents(&self) -> u64 {
        self.items
            .iter()
            .fold(0u64, |acc, i| acc.saturating_add(i.unit_cents * i.qty))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_cart_total() {
        let mut cart = Cart::default();
        cart.add(LineItem {
            sku: "BOOK-1".to_string(),
            unit_cents: 1500,
            qty: 2,
        });
        assert_eq!(cart.total_cents(), 3000);
    }
}

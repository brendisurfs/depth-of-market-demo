#[allow(unused)]
use std::collections::{HashMap, VecDeque};

use rust_decimal::Decimal;
use rust_decimal_macros::dec;

// for now, we are just keeping count of bids and asks.
#[derive(Debug, Default)]
struct BidAskList {
    bid_prices: VecDeque<usize>,
    ask_prices: VecDeque<usize>,
}

/// Defines the structure of the dom tree,
/// where one side is buy orders and one side is sell orders.
#[derive(Debug, Default)]
struct OrderBook {
    spread_ratio: Decimal,
    last_close_price: Decimal,
    bid_prices: HashMap<Decimal, usize>,
    ask_prices: HashMap<Decimal, usize>,
}

// Private Impls
impl OrderBook {
    fn calculate_spread(&mut self) {
        println!("Last close: {}", self.last_close_price);
        println!("Ask prices: {:#?}", self.ask_prices);

        let mut lowest_ask_collection = self
            .ask_prices
            .iter()
            .filter(|(price, volume)| *price >= &self.last_close_price && **volume > 0_usize)
            .map(|v| v.0)
            .collect::<Vec<_>>();
        lowest_ask_collection.sort();

        let Some(lowest_ask_price) = lowest_ask_collection.first() else {
            println!("Failed to find the closest ask");
            return;
        };

        let mut highest_bid_collection = self
            .bid_prices
            .iter()
            .filter(|(price, volume)| *price <= &self.last_close_price && **volume != 0)
            .map(|v| v.0)
            .collect::<Vec<_>>();

        highest_bid_collection.sort();

        let Some(highest_bid_price) = highest_bid_collection.first() else {
            return;
        };

        let Some(spread) = lowest_ask_price.checked_sub(**highest_bid_price) else {
            println!("Checked sub failed for spread");
            return;
        };

        self.spread_ratio = spread;
    }

    /// fits the price to the nearest spread value.
    fn fit_to_spread(&self, price: Decimal) -> Decimal {
        // we need to calculate how many spread increments fit in the current price.
        // multiply increments and spread to get the fit price.
        (price / self.spread_ratio)
            .round()
            .saturating_mul(self.spread_ratio)
    }

    /// fits the market price to the nearest high price.
    fn fit_to_spread_ceil(&self, price: Decimal) -> Decimal {
        (price / self.spread_ratio)
            .ceil()
            .saturating_mul(self.spread_ratio)
    }
    /// Fits the price to the nearest low price
    fn fit_to_spread_floor(&self, price: Decimal) -> Decimal {
        (price / self.spread_ratio)
            .floor()
            .saturating_mul(self.spread_ratio)
    }
}

// Public API
impl OrderBook {
    pub fn new(close_price: Decimal) -> Self {
        Self {
            spread_ratio: dec!(0.25),
            last_close_price: close_price,
            ..Default::default()
        }
    }
}

fn main() {
    let order_book = OrderBook::new(dec!(1002.25));
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use crate::OrderBook;

    #[test]
    fn test_order_book_spread() {
        let mut order_book = OrderBook::new(dec!(1002.25));
        order_book.bid_prices.insert(dec!(1002.1), 1);
        order_book.ask_prices.insert(dec!(1002.9), 1);

        order_book.calculate_spread();

        let wanted_spread_ratio = dec!(0.8);
        assert_eq!(order_book.spread_ratio, wanted_spread_ratio);
    }
}

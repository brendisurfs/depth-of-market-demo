#![allow(unused)]
use std::collections::BTreeMap;
use std::collections::{HashMap, VecDeque};

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use uuid::Uuid;

#[derive(Debug, Clone, Copy)]
enum Side {
    Bid,
    Ask,
}

#[derive(Debug)]
struct Order {
    id: Uuid,
    side: Side,
    price: Decimal,
    quantity: usize,
}

#[derive(Debug, Default)]
/// This structure groups orders by Price level,
/// * `orders`: a collection of orders for the given price level.
struct PriceGroup {
    orders: Vec<Order>,
}

impl PriceGroup {
    pub fn add_order(&mut self, order: Order) {
        self.orders.push(order);
    }
}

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
    spread: Decimal,
    bids: BTreeMap<Decimal, PriceGroup>,
    asks: BTreeMap<Decimal, PriceGroup>,
}

// Private Impls
impl OrderBook {
    /// fits the price to the nearest spread value.
    fn fit_to_spread(&self, price: Decimal) -> Decimal {
        // we need to calculate how many spread increments fit in the current price.
        // multiply increments and spread to get the fit price.
        (price / self.spread).round().saturating_mul(self.spread)
    }

    /// fits the market price to the nearest high price.
    fn fit_to_spread_ceil(&self, price: Decimal) -> Decimal {
        (price / self.spread).ceil().saturating_mul(self.spread)
    }
    /// Fits the price to the nearest low price
    fn fit_to_spread_floor(&self, price: Decimal) -> Decimal {
        (price / self.spread).floor().saturating_mul(self.spread)
    }
}

// Public API
impl OrderBook {
    pub fn new(spread: Decimal) -> Self {
        Self {
            spread,
            ..Default::default()
        }
    }

    pub fn best_bid(&self) -> Option<Decimal> {
        self.bids.keys().next_back().copied()
    }
    pub fn best_ask(&self) -> Option<Decimal> {
        self.asks.keys().next().copied()
    }

    /// calculates the current spread of the order book.
    pub fn current_spread(&self) -> Option<Decimal> {
        match (self.best_bid(), self.best_ask()) {
            (Some(bid), Some(ask)) => Some(ask - bid),
            _ => None,
        }
    }

    /// Places an order in the DOM.
    ///
    /// * `price`:
    /// * `side`:
    pub fn place_order(&mut self, price: Decimal, side: Side) -> Uuid {
        let fit_price = match side {
            Side::Bid => self.fit_to_spread_floor(price),
            Side::Ask => self.fit_to_spread_ceil(price),
        };

        let order_id = Uuid::new_v4();
        let order = Order {
            id: order_id,
            side,
            quantity: 1,
            price: fit_price,
        };

        let order_map = match side {
            Side::Bid => &mut self.bids,
            Side::Ask => &mut self.asks,
        };

        order_map
            .entry(fit_price)
            .or_insert_with(PriceGroup::default)
            .add_order(order);

        order_id
    }
}

fn main() {
    let order_book = OrderBook::new(dec!(1002.25));
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use crate::{OrderBook, Side};

    #[test]
    fn test_order_book_spread() {
        let mut order_book = OrderBook::new(dec!(0.1));
        order_book.place_order(dec!(100.0), Side::Bid);
        order_book.place_order(dec!(101.0), Side::Ask);

        println!("{:?}", order_book.current_spread());
    }
}

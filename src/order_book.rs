//! Building an Order Book
//! This is an attempt at building an order book to better learn how complex trading systems work .
//! This is by no means perfect or production grade. This is just a learning exercise for me.
//! I am attempting to implement a fixed size spread to reduce calculation complexity for now.
//!
//! References:
//! https://www.investopedia.com/terms/m/marketdepth.asp

use std::collections::BTreeMap;
use std::collections::{HashMap, VecDeque};

use rust_decimal::Decimal;
use rust_decimal::prelude::Zero;
use rust_decimal_macros::dec;
use tracing::{debug, instrument, trace};
use uuid::Uuid;

use crate::price_level::{self, PriceLevel};

#[derive(Debug, Clone, Copy)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone)]
pub struct Order {
    pub id: Uuid,
    pub side: Side,
    pub price: Decimal,
    pub quantity: Decimal,
}

#[derive(Debug, Clone)]
pub struct OrderFill {
    pub maker_order_id: Uuid,
    pub taker_order_id: Uuid,
    pub price: Decimal,
    pub quantity: Decimal,
}

/// Key information from the order book.
///
/// * `best_bid`: the current best bid, if any.
/// * `best_ask`: the current best ask, if any.
/// * `current_spread`: the current spread, if any.
#[derive(Debug)]
pub struct Report {
    pub best_bid: Option<Decimal>,
    pub best_ask: Option<Decimal>,
    pub current_spread: Option<Decimal>,
}

/// Information from processing the requested order.
///
/// * `order_id`: the generated id of the order.
/// * `filled_orders`: a list of orders that were successfully filled.
#[derive(Debug)]
pub struct OrderResponse {
    pub order_id: Uuid,
    pub avg_fill_price: Decimal,
    pub filled_orders: Vec<OrderFill>,
}
/// utility function to find the average price of filled orders.
///
/// * `filled_orders`: a list of filled orders to avg.
pub fn fit_avg_fill_price(filled_orders: &[OrderFill]) -> Decimal {
    let fill_count = filled_orders.len();
    if fill_count.is_zero() {
        return dec!(0);
    };
    let fill_sum = filled_orders.iter().map(|v| v.price).sum::<Decimal>();

    fill_sum / Decimal::from(fill_count)
}

/// Defines the structure of the dom tree,
/// where one side is buy orders and one side is sell orders.
#[derive(Debug, Default)]
pub struct OrderBook {
    spread: Decimal,
    last_close_price: Decimal,
    bids: BTreeMap<Decimal, PriceLevel>,
    asks: BTreeMap<Decimal, PriceLevel>,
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

    /// matches an order with an opposite side order.
    ///
    /// * `order`: the placed order that will be sorted into a price level.
    #[instrument(skip_all)]
    fn match_and_fill_order(&mut self, order: &Order) -> Vec<OrderFill> {
        let mut remaining_qty = order.quantity;
        let mut filled_orders = Vec::<OrderFill>::new();

        while remaining_qty > dec!(0) {
            let some_price_match = match order.side {
                Side::Buy => self
                    .asks
                    .keys()
                    .next()
                    .copied()
                    .filter(|ask_price| *ask_price <= order.price),

                Side::Sell => self
                    .bids
                    .keys()
                    .next_back()
                    .copied()
                    .filter(|bid_price| *bid_price >= order.price),
            };

            let Some(matched_price) = some_price_match else {
                break;
            };

            trace!(mp = ?matched_price, rq = ?remaining_qty, "Match found");
            let opposite_order_map = match order.side {
                Side::Buy => &mut self.asks,
                Side::Sell => &mut self.bids,
            };

            if let Some(price_level) = opposite_order_map.get_mut(&matched_price) {
                while let Some(matched_order) = price_level.orders.first().cloned() {
                    let fill_qty = remaining_qty.min(matched_order.quantity);

                    filled_orders.push(OrderFill {
                        taker_order_id: order.id,
                        maker_order_id: matched_order.id,
                        price: matched_price,
                        quantity: fill_qty,
                    });

                    let new_qty = matched_order.quantity - fill_qty;

                    // if we have more quantity to fill, we update the orders quantity
                    // with the remainder to reflect the portion that was filled.
                    if new_qty > dec!(0) {
                        price_level.update_order_qty(matched_order.id, new_qty);
                    } else {
                        price_level.remove_order(matched_order.id);
                    }

                    remaining_qty -= fill_qty;
                    if remaining_qty == dec!(0) {
                        break;
                    }
                }
            }

            // remove any empty orders in our price level.
            if opposite_order_map
                .get(&matched_price)
                .is_some_and(|l| l.orders.is_empty())
            {
                opposite_order_map.remove(&matched_price);
            }

            if remaining_qty == dec!(0) {
                break;
            }
        }

        filled_orders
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

    /// Generates a report of the best bid, best ask, and current spread.
    pub fn report(&self) -> Report {
        Report {
            best_bid: self.best_bid(),
            best_ask: self.best_ask(),
            current_spread: self.current_spread(),
        }
    }

    // shows the entire order book.
    // eventually, this will just be sending data to a channel to update somewhere else.
    pub fn show(&self) {
        println!("Bids: {:#?}", self.bids);
        println!("Asks: {:#?}", self.asks);
    }

    /// Places an order in the DOM.
    ///
    /// * `limit_price`: the price that the order is being placed at.
    /// * `side`: the side, either bid or ask, to place the  order on.
    pub fn place_limit_order(
        &mut self,
        limit_price: Decimal,
        quantity: Decimal,
        side: Side,
    ) -> OrderResponse {
        let order_id = Uuid::new_v4();
        let place_order_span = tracing::trace_span!("limit_order", side = ?side);
        let _entered = place_order_span.enter();

        trace!("Fitting order to price increments");
        // if the order is a Buy order, we should favor the lowest fit price.
        // With a Sell order, we should favor the highest fit price.
        let fit_limit_price = match side {
            Side::Buy => self.fit_to_spread_floor(limit_price),
            Side::Sell => self.fit_to_spread_ceil(limit_price),
        };

        let order = Order {
            id: order_id,
            side,
            quantity,
            price: fit_limit_price,
        };

        trace!("Matching and filling order quantity");
        let filled_orders = self.match_and_fill_order(&order);
        let remaining_qty = quantity - filled_orders.iter().map(|v| v.quantity).sum::<Decimal>();

        // if we have any remaining orders to fill, add them to the appropriate price level.
        if remaining_qty > dec!(0) {
            trace!(remaining_qty = ?remaining_qty);

            let order_map = match side {
                Side::Buy => &mut self.bids,
                Side::Sell => &mut self.asks,
            };

            order_map
                .entry(fit_limit_price)
                .or_insert_with(PriceLevel::default)
                .add_order(Order {
                    id: order.id,
                    side: order.side,
                    price: fit_limit_price,
                    quantity: remaining_qty,
                });
        }

        OrderResponse {
            order_id,
            avg_fill_price: fit_avg_fill_price(&filled_orders),
            filled_orders,
        }
    }
}

#[cfg(test)]
mod order_book_tests {
    use rust_decimal_macros::dec;
    use tracing::{Level, info};

    use crate::order_book::{self, OrderBook, OrderResponse, Side};

    #[test]
    fn test_order_filling() {
        let mut order_book = OrderBook::new(dec!(0.1));

        let OrderResponse {
            order_id: bid_id,
            filled_orders: bid_fills,
            ..
        } = order_book.place_limit_order(dec!(100.0), dec!(5), Side::Buy);

        let OrderResponse {
            order_id: ask_id,
            filled_orders: ask_fills,
            ..
        } = order_book.place_limit_order(dec!(100.0), dec!(2), Side::Sell);

        let Some(sell_fill) = ask_fills.first() else {
            panic!("First ask fill not found");
        };

        assert_eq!(ask_fills.len(), 1, "ask fills length should be 1");
        assert_eq!(sell_fill.maker_order_id, bid_id,);
        assert_eq!(sell_fill.taker_order_id, ask_id);
        assert_eq!(sell_fill.price, dec!(100.0));
    }

    #[test]
    fn test_no_fill() {
        let mut order_book = OrderBook::new(dec!(0.1));

        let OrderResponse {
            order_id: bid_id,
            filled_orders: bid_fills,
            ..
        } = order_book.place_limit_order(dec!(100.0), dec!(5), Side::Buy);

        let OrderResponse {
            order_id: ask_id,
            filled_orders: ask_fills,
            ..
        } = order_book.place_limit_order(dec!(100.1), dec!(5), Side::Sell);

        let order_book_report = order_book.report();
        assert!(ask_fills.is_empty());
    }

    #[test]
    fn fill_across_levels() {
        let mut order_book = OrderBook::new(dec!(0.05));
        order_book.place_limit_order(dec!(100.75), dec!(5), Side::Sell);
        order_book.place_limit_order(dec!(101.0), dec!(5), Side::Sell);

        let res = order_book.place_limit_order(dec!(101.0), dec!(8), Side::Buy);
        assert_eq!(res.filled_orders.len(), 2);
        dbg!(res.filled_orders);
        order_book.show();
    }
}

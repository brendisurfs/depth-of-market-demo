#![allow(unused)]
mod account;
mod order_book;
mod price_level;
use order_book::OrderBook;
use rust_decimal_macros::dec;
use tracing::Level;

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(Level::TRACE)
        .init();

    let order_book = OrderBook::new(dec!(1002.25));
}

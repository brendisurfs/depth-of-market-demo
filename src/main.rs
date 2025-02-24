#![allow(unused)]
mod order_book;
mod price_level;
use order_book::OrderBook;
use rust_decimal_macros::dec;

fn main() {
    let order_book = OrderBook::new(dec!(1002.25));
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use crate::order_book::{OrderBook, Side};

    #[test]
    fn test_order_book_spread() {
        let mut order_book = OrderBook::new(dec!(0.1));
        order_book.place_order(dec!(100.0), dec!(5), Side::Buy);
        order_book.place_order(dec!(100.23), dec!(1), Side::Sell);

        println!("{:?}", order_book.current_spread());
    }
}

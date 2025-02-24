use rust_decimal::Decimal;
use uuid::Uuid;

use crate::order_book::Order;

#[derive(Debug, Default)]
/// This structure groups orders by Price level, with whatever increment we have.
/// * `orders`: a collection of orders for the given price level.
pub struct PriceLevel {
    pub orders: Vec<Order>,
    pub total_order_qty: Decimal,
}

impl PriceLevel {
    pub fn add_order(&mut self, order: Order) {
        self.total_order_qty += order.quantity;
        self.orders.push(order);
    }

    /// removes an order from active orders on the price level, either on order cancel or if an
    /// order fills an opposite order within its range (depending on the side).
    ///
    /// * `order_id`: the id of the order to cancel.
    pub fn remove_order(&mut self, order_id: Uuid) {
        // 1. Find the index of the order if any,
        // 2. remove that order from the Vec.
        if let Some(order_idx) = self.orders.iter().position(|order| order.id == order_id) {
            let removed_order = self.orders.remove(order_idx);
            self.total_order_qty -= removed_order.quantity;
        };
    }

    /// Updates an orders quantity in the situation that it has been partially filled.
    ///
    /// * `order_id`: the id of the order to mutate
    /// * `new_qty`: the new quantity to update the order to.
    pub fn update_order_qty(&mut self, order_id: Uuid, new_qty: Decimal) {
        if let Some(order) = self.orders.iter_mut().find(|order| order.id == order_id) {
            // need to swap out the quantity that is contributing to the total quantity.
            self.total_order_qty -= order.quantity;
            self.total_order_qty += new_qty;
            order.quantity = new_qty;
        };
    }
}

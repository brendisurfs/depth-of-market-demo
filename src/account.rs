//! This file holds all functions related to account functionality.
//! The goal is to allow accounts to interact with the order book in a programmatic manner.
//! Currently a work in progress.
use rust_decimal::Decimal;
use tracing::warn;
use uuid::Uuid;

#[derive(Debug)]
pub struct Account {
    id: Uuid,

    // the total account value +/- any open positions.
    equity: Decimal,

    // the total amount of assets available.
    account_balance: Decimal,
}

impl Account {
    pub fn new(init_capital: Decimal) -> Self {
        Account {
            id: Uuid::new_v4(),
            equity: init_capital,
            account_balance: init_capital,
        }
    }

    pub fn subtract_amount(&mut self, amount: Decimal) {
        // check if we have enough
        if self.equity < amount {
            // probably should close the account if this happens.
            warn!("Not enough money");
            return;
        }

        self.equity -= amount;
        todo!("Implement transaction spend")
    }

    // adds to our equity in event of Profit or short selling.
    pub fn add_amount(&mut self, amount: Decimal) {
        self.equity += amount;
    }
}

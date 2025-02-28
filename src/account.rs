use rust_decimal::Decimal;
use tracing::warn;
use uuid::Uuid;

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

    /// TODO: Better name than this.
    ///
    /// * `amount`: the amount of money to remove from the account when buying.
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

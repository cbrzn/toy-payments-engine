use std::collections::{HashMap, HashSet};

use rust_decimal::prelude::*;
use serde::{Deserialize, Serialize};

use crate::transaction::{Transaction, TransactionType};

#[derive(Debug, Clone, PartialEq)]
pub struct Client {
    pub id: u16,
    pub available: Decimal,
    pub held: Decimal,
    pub locked: bool,
    pub disputed_transactions: HashSet<u32>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
pub struct ClientDTO {
    pub id: u16,
    pub available: Decimal,
    pub held: Decimal,
    pub total: Decimal,
    pub locked: bool,
}

impl From<Client> for ClientDTO {
    fn from(value: Client) -> Self {
        Self {
            id: value.id,
            available: value.available,
            held: value.held,
            total: value.available + value.held,
            locked: value.locked,
        }
    }
}

impl Client {
    pub fn new(id: u16) -> Self {
        Self {
            id,
            available: dec!(0),
            held: dec!(0),
            locked: false,
            disputed_transactions: HashSet::new(),
        }
    }

    fn tx_is_disputed(&self, referenced_tx_id: u32) -> bool {
        self.disputed_transactions.contains(&referenced_tx_id)
    }

    pub fn process_transaction(
        &mut self,
        transaction: &Transaction,
        previous_transactions: &mut HashMap<u32, Transaction>,
    ) {
        if self.locked {
            return;
        }

        match transaction.tx_type {
            TransactionType::Deposit { amount } => {
                self.available += amount;
                previous_transactions.insert(transaction.id, *transaction);
            }
            TransactionType::Withdraw { amount } => {
                if self.available >= amount {
                    self.available -= amount;
                    previous_transactions.insert(transaction.id, *transaction);
                }
            }
            TransactionType::Dispute => {
                let referenced_tx = previous_transactions.get(&transaction.id);
                if let Some(tx) = referenced_tx
                    && !self.tx_is_disputed(tx.id)
                    && let TransactionType::Deposit { amount } = tx.tx_type
                {
                    self.held += amount;
                    self.available -= amount;
                    self.disputed_transactions.insert(tx.id);
                };
            }
            TransactionType::Resolve => {
                let referenced_tx = previous_transactions.get(&transaction.id);
                if let Some(tx) = referenced_tx
                    && self.tx_is_disputed(tx.id)
                    && let TransactionType::Deposit { amount } = tx.tx_type
                {
                    self.held -= amount;
                    self.available += amount;
                    self.disputed_transactions.remove(&transaction.id);
                }
            }
            TransactionType::Chargeback => {
                let referenced_tx = previous_transactions.get(&transaction.id);
                if let Some(tx) = referenced_tx
                    && self.tx_is_disputed(tx.id)
                    && let TransactionType::Deposit { amount } = tx.tx_type
                {
                    self.held -= amount;
                    self.locked = true;
                    self.disputed_transactions.remove(&transaction.id);
                }
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::Client;
    use crate::transaction::{Transaction, TransactionType};
    use rust_decimal::dec;

    #[test]
    fn deposit_increments_available() {
        let mut client = Client::new(1);

        client.process_transaction(
            &Transaction::new(1, TransactionType::Deposit { amount: dec!(2) }),
            &mut HashMap::new(),
        );
        assert_eq!(client.available, dec!(2));
    }

    #[test]
    fn withdraw_decrease_available() {
        let mut client = Client::new(1);
        let mut transactions = HashMap::new();

        let deposit_tx = Transaction::new(1, TransactionType::Deposit { amount: dec!(2) });
        let withdraw_tx = Transaction::new(2, TransactionType::Withdraw { amount: dec!(1) });

        client.process_transaction(&deposit_tx, &mut transactions);
        client.process_transaction(&withdraw_tx, &mut transactions);
        assert_eq!(client.available, dec!(1));
    }

    #[test]
    fn withdraw_dont_decrease_available_if_not_enough_funds() {
        let mut client = Client::new(1);
        let mut transactions = HashMap::new();

        let deposit_tx = Transaction::new(1, TransactionType::Deposit { amount: dec!(2) });
        let withdraw_tx = Transaction::new(2, TransactionType::Withdraw { amount: dec!(3) });
        client.process_transaction(&deposit_tx, &mut transactions);
        client.process_transaction(&withdraw_tx, &mut transactions);
        assert_eq!(client.available, dec!(2));
    }

    #[test]
    fn dispute_on_deposit_increases_held_and_decreases_available() {
        let mut client = Client::new(1);
        let mut transactions = HashMap::new();

        let deposit_tx = Transaction::new(10, TransactionType::Deposit { amount: dec!(2) });
        let dispute_tx = Transaction::new(10, TransactionType::Dispute);
        client.process_transaction(&deposit_tx, &mut transactions);
        client.process_transaction(&dispute_tx, &mut transactions);
        assert_eq!(client.available, dec!(0));
        assert_eq!(client.held, dec!(2));
    }

    #[test]
    fn dispute_then_resolve_keep_previous_amounts() {
        let mut client = Client::new(1);
        let mut transactions = HashMap::new();

        let deposit_tx = Transaction::new(10, TransactionType::Deposit { amount: dec!(2) });
        let dispute_tx = Transaction::new(10, TransactionType::Dispute);
        client.process_transaction(&deposit_tx, &mut transactions);
        assert_eq!(client.available, dec!(2));
        assert_eq!(client.held, dec!(0));
        client.process_transaction(&dispute_tx, &mut transactions);
        assert_eq!(client.available, dec!(0));
        assert_eq!(client.held, dec!(2));

        let resolve_tx = Transaction::new(10, TransactionType::Resolve);
        client.process_transaction(&resolve_tx, &mut transactions);
        assert_eq!(client.available, dec!(2));
        assert_eq!(client.held, dec!(0));
    }

    #[test]
    fn dispute_then_chargeback_removes_held_and_locks() {
        let mut client = Client::new(1);
        let mut transactions = HashMap::new();

        let deposit_tx = Transaction::new(10, TransactionType::Deposit { amount: dec!(2) });
        let dispute_tx = Transaction::new(10, TransactionType::Dispute);
        client.process_transaction(&deposit_tx, &mut transactions);
        assert_eq!(client.available, dec!(2));
        assert_eq!(client.held, dec!(0));
        client.process_transaction(&dispute_tx, &mut transactions);
        assert_eq!(client.available, dec!(0));
        assert_eq!(client.held, dec!(2));

        let resolve_tx = Transaction::new(10, TransactionType::Chargeback);
        client.process_transaction(&resolve_tx, &mut transactions);
        assert_eq!(client.available, dec!(0));
        assert_eq!(client.held, dec!(0));
        assert!(client.locked);
    }

    #[test]
    fn dispute_twice_do_nothing() {
        let mut client = Client::new(1);
        let mut transactions = HashMap::new();

        let deposit_tx = Transaction::new(10, TransactionType::Deposit { amount: dec!(2) });
        let dispute_tx = Transaction::new(10, TransactionType::Dispute);
        client.process_transaction(&deposit_tx, &mut transactions);
        assert_eq!(client.available, dec!(2));
        assert_eq!(client.held, dec!(0));
        client.process_transaction(&dispute_tx, &mut transactions);
        assert_eq!(client.available, dec!(0));
        assert_eq!(client.held, dec!(2));

        client.process_transaction(&dispute_tx, &mut transactions);
        assert_eq!(client.available, dec!(0));
        assert_eq!(client.held, dec!(2));
    }

    #[test]
    fn resolve_a_not_disputed_do_nothing() {
        let mut client = Client::new(1);
        let mut transactions = HashMap::new();

        let deposit_tx = Transaction::new(10, TransactionType::Deposit { amount: dec!(2) });
        let resolve_tx = Transaction::new(10, TransactionType::Resolve);
        client.process_transaction(&deposit_tx, &mut transactions);
        assert_eq!(client.available, dec!(2));
        assert_eq!(client.held, dec!(0));
        client.process_transaction(&resolve_tx, &mut transactions);
        assert_eq!(client.available, dec!(2));
        assert_eq!(client.held, dec!(0));
    }

    #[test]
    fn locked_account_rejects_subsequent_transactions() {
        let mut client = Client::new(1);
        let mut transactions = HashMap::new();

        let deposit_tx = Transaction::new(10, TransactionType::Deposit { amount: dec!(2) });
        let dispute_tx = Transaction::new(10, TransactionType::Dispute);
        client.process_transaction(&deposit_tx, &mut transactions);
        assert_eq!(client.available, dec!(2));
        assert_eq!(client.held, dec!(0));
        client.process_transaction(&dispute_tx, &mut transactions);
        assert_eq!(client.available, dec!(0));
        assert_eq!(client.held, dec!(2));

        let resolve_tx = Transaction::new(10, TransactionType::Chargeback);
        client.process_transaction(&resolve_tx, &mut transactions);
        assert_eq!(client.available, dec!(0));
        assert_eq!(client.held, dec!(0));
        assert!(client.locked);

        let deposit_tx = Transaction::new(11, TransactionType::Deposit { amount: dec!(2) });
        client.process_transaction(&deposit_tx, &mut transactions);
        assert_eq!(client.available, dec!(0));
        assert_eq!(client.held, dec!(0));
        assert!(client.locked);
    }

    #[test]
    fn dispute_a_non_existant_tx_do_nothing() {
        let mut client = Client::new(1);
        let mut transactions = HashMap::new();

        let dispute_tx = Transaction::new(10, TransactionType::Dispute);
        client.process_transaction(&dispute_tx, &mut transactions);
        assert_eq!(client.available, dec!(0));
        assert_eq!(client.held, dec!(0));
    }

    #[test]
    fn resolve_a_non_existant_tx_do_nothing() {
        let mut client = Client::new(1);
        let mut transactions = HashMap::new();

        let resolve = Transaction::new(10, TransactionType::Resolve);
        client.process_transaction(&resolve, &mut transactions);
        assert_eq!(client.available, dec!(0));
        assert_eq!(client.held, dec!(0));
    }

    #[test]
    fn chargeback_a_non_existant_tx_do_nothing() {
        let mut client = Client::new(1);
        let mut transactions = HashMap::new();

        let chargeback = Transaction::new(10, TransactionType::Chargeback);
        client.process_transaction(&chargeback, &mut transactions);
        assert_eq!(client.available, dec!(0));
        assert_eq!(client.held, dec!(0));
    }

    #[test]
    fn decimals_are_correctly_handled() {
        let mut client = Client::new(1);
        let mut transactions = HashMap::new();

        let deposit1 = Transaction::new(10, TransactionType::Deposit { amount: dec!(0.1) });
        let deposit2 = Transaction::new(11, TransactionType::Deposit { amount: dec!(0.2) });

        client.process_transaction(&deposit1, &mut transactions);
        client.process_transaction(&deposit2, &mut transactions);

        assert_eq!(client.available, dec!(0.3));
    }
}

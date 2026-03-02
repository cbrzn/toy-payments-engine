use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::TxEngineError;

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum TransactionType {
    Deposit { amount: Decimal },
    Withdraw { amount: Decimal },
    Dispute,
    Resolve,
    Chargeback,
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub struct Transaction {
    pub id: u32,
    pub tx_type: TransactionType,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
pub struct TransactionDTO {
    #[serde(rename = "type")]
    pub tx_type: String,
    pub client: u16,
    pub tx: u32,
    pub amount: Option<Decimal>,
}

impl TryFrom<TransactionDTO> for Transaction {
    type Error = TxEngineError;

    fn try_from(value: TransactionDTO) -> Result<Self, Self::Error> {
        let tx_type = match value.tx_type.as_str() {
            "deposit" => value
                .amount
                .map(|amount| TransactionType::Deposit { amount }),
            "withdrawal" => value
                .amount
                .map(|amount| TransactionType::Withdraw { amount }),
            "dispute" => Some(TransactionType::Dispute),
            "resolve" => Some(TransactionType::Resolve),
            "chargeback" => Some(TransactionType::Chargeback),
            _ => None,
        };

        tx_type
            .map(|t| Transaction::new(value.tx, t))
            .ok_or(TxEngineError::TransactionTypeNotSupported(value.tx_type))
    }
}

impl Transaction {
    pub fn new(id: u32, tx_type: TransactionType) -> Self {
        Transaction { id, tx_type }
    }
}

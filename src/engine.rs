use std::collections::HashMap;

use crate::{client::Client, transaction::Transaction};

#[derive(Clone, PartialEq, Debug)]
pub struct EngineInformation {
    pub client: Client,
    pub transactions: HashMap<u32, Transaction>,
}

impl EngineInformation {
    pub fn new(client_id: u16) -> Self {
        EngineInformation {
            client: Client::new(client_id),
            transactions: HashMap::new(),
        }
    }
}

#[derive(Default)]
pub struct Engine {
    pub registry: HashMap<u16, EngineInformation>,
}

impl Engine {
    pub fn handle(&mut self, client_id: u16, transaction: Transaction) {
        let info = self
            .registry
            .entry(client_id)
            .or_insert_with(|| EngineInformation::new(client_id));

        info.client
            .process_transaction(&transaction, &mut info.transactions);
    }
}

use std::{env, io};

mod client;
mod engine;
mod error;
mod transaction;

use crate::{
    client::ClientDTO,
    engine::Engine,
    error::TxEngineError,
    transaction::{Transaction, TransactionDTO},
};

fn main() -> Result<(), TxEngineError> {
    let args: Vec<String> = env::args().collect();
    let file_path = args.get(1);

    match file_path {
        None => Err(TxEngineError::InputFileMissing),
        Some(path) => {
            let mut reader = csv::ReaderBuilder::new()
                .flexible(true)
                .from_path(path)
                .map_err(|_| TxEngineError::InputFileNotFound(path.into()))?;

            let mut engine = Engine::default();
            for result in reader.deserialize::<TransactionDTO>() {
                let tx_dto =
                    result.map_err(|e| TxEngineError::InputFileMalformed(e.to_string()))?;
                let client_id = tx_dto.client;
                let transaction: Transaction = tx_dto.try_into()?;

                engine.handle(client_id, transaction);
            }

            let mut writer = csv::Writer::from_writer(io::stdout());
            for (_, info) in engine.registry {
                let dto: ClientDTO = info.client.into();
                writer.serialize(dto)?;
            }

            Ok(())
        }
    }
}

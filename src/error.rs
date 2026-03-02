use thiserror::Error;

#[derive(Error, Debug)]
pub enum TxEngineError {
    #[error("Transaction type `{0}` not supported")]
    TransactionTypeNotSupported(String),

    #[error(transparent)]
    CsvError(#[from] csv::Error),

    #[error("Input file with name `{0}` not found")]
    InputFileNotFound(String),

    #[error("Input file argument missing in run command")]
    InputFileMissing,

    #[error("Input file content is not the expected: `{0}`")]
    InputFileMalformed(String),
}

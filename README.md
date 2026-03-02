# Toy Payments Engine

Rust implementation of a toy payments engine, that reads a series of transactions from a CSV, updates client accounts, handles disputes and chargebacks, and the outputs the state of clients accounts as a CSV.


### Run and test

Run the app to generate a clients file from a given transaction file
```shell
cargo run -- TRANSACTIONS_FILE_PATH.csv > OUTPUT_PATH.csv
```

Run unit tests
```shell
cargo test
```

### Design

- The `Engine` acts as the entry point and handles routing, keeping business logic isolated in `Client`. This means alternative input sources (e.g. a web server) could be added without touching core logic.
- CSV entries are streamed, the full dataset is not loaded into memory.
- `HashMap` and `HashSet` are used to store transaction history and disputed transaction IDs, allowing O(1) lookups instead of scanning large datasets.

### Correctness

- Unit tests have been written in the `Client` entity because here the core logic of the app has been written (particularly in the `process_transaction` method).
- There's a `./data/transactions.csv` file that has helped to test the system end-to-end with sample data.
- Input is parsed through `TransactionDTO` before being converted into domain types via `TryFrom`, ensuring malformed or unsupported transaction types are caught at the boundary and never reach business logic
- `rust_decimal` is used for all monetary amounts to avoid floating point precision issues and guarantee correct 4 decimal place handling
- `thiserror` has been used to correctly expose errors from third party libraries (like csv)

### Assumptions

- **Important**: Dispute, resolve, and chargeback operations are only applied to deposit transactions. The behavior to dispute withdrawals is undefined, though the code is structured to make adding those rules straightforward if needed.
- When a chargeback happens, there's no way to unlock the account, because chargebacks are explicitly defined as "final state of dispute"
- If a transaction is already disputed and it is tried to be disputed again, that second transaction will be ignored.

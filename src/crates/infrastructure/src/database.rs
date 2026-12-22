//! The site's database: the pool its connections are taken from, the unit of work and the
//! transactions a request runs in, the writes kept back and sent together, the migrations, the
//! copies `pg_dump` makes and `pg_restore` puts back, database access kept in a file the site reads
//! without its database, whether a failure is the database out of reach, and its address kept out
//! of what a script says. What is kept in it is in `postgres` and `read_models`.

pub mod batching_connection;
pub mod file_database_access;
pub mod migrate;
pub mod pg_dump;
pub mod pg_restore;
pub mod pool;
pub mod read_only_transaction_behaviour;
pub mod transaction_behaviour;
pub mod unit_of_work;
pub mod unreachable;
pub mod without_address;

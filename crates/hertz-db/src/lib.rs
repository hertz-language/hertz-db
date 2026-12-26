//! Database-neutral contracts; no vendor driver bundled.
pub mod connection;
pub mod driver;
pub mod error;
pub mod query;
pub mod value;
pub use connection::{Connection, Transaction};
pub use driver::DriverInfo;
pub use error::DatabaseError;
pub use query::{Column, Query, QueryResult, Row};
pub use value::Value;

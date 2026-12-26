//! Connection and transaction contracts.
use crate::{DatabaseError, Query, QueryResult};
pub trait Connection: Send {
    /// Executes a parameterized query.
    ///
    /// # Errors
    /// Returns connection, query, decoding, or unsupported-operation errors.
    fn execute(&mut self, query: &Query) -> Result<QueryResult, DatabaseError>;
    /// Begins a transaction scoped to this connection.
    ///
    /// # Errors
    /// Returns an error when transaction creation fails.
    fn begin(&mut self) -> Result<Box<dyn Transaction + '_>, DatabaseError>;
}
pub trait Transaction {
    /// Executes a query inside the transaction.
    ///
    /// # Errors
    /// Returns query or decoding errors.
    fn execute(&mut self, query: &Query) -> Result<QueryResult, DatabaseError>;
    /// Commits this transaction.
    ///
    /// # Errors
    /// Returns an error if commit fails.
    fn commit(self: Box<Self>) -> Result<(), DatabaseError>;
    /// Rolls back this transaction.
    ///
    /// # Errors
    /// Returns an error if rollback fails.
    fn rollback(self: Box<Self>) -> Result<(), DatabaseError>;
}

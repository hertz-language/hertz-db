//! Database error categories.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatabaseError {
    Configuration(String),
    Connection(String),
    Query(String),
    Decode(String),
    Transaction(String),
    Unsupported(String),
}

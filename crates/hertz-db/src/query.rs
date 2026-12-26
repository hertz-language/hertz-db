//! Query and result values.
use crate::Value;
#[derive(Debug, Clone, PartialEq)]
pub struct Query {
    pub statement: String,
    pub parameters: Vec<Value>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    pub name: String,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub values: Vec<Value>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct QueryResult {
    pub columns: Vec<Column>,
    pub rows: Vec<Row>,
    pub affected_rows: u64,
}

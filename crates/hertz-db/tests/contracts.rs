use hertz_db::{Query, Value};
#[test]
fn parameters_remain_separate() {
    let q = Query {
        statement: "select * from users where id = ?".into(),
        parameters: vec![Value::Integer(42)],
    };
    assert_eq!(q.parameters, vec![Value::Integer(42)]);
    assert!(q.statement.contains('?'));
}

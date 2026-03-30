use ::sqlparser::ast::{Query, With};

use self::into_set_expr::IntoSetExpr;

/// Simple builder for SQL query.
///
/// Supported body expressins: Select, Update and raw SetExpr
pub fn query<T>(body: T, with: Option<With>) -> Query
where
    T: IntoSetExpr,
{
    Query {
        with,
        body: body.into_set_expr(),
        order_by: None,
        limit_clause: None,
        fetch: None,
        locks: vec![],
        for_clause: None,
        settings: None,
        format_clause: None,
        pipe_operators: vec![],
    }
}

mod into_set_expr {
    use ::sqlparser::ast::{Select, SetExpr, Update};

    pub(super) trait IntoSetExpr {
        fn into_set_expr(self) -> Box<SetExpr>;
    }

    impl IntoSetExpr for Update {
        fn into_set_expr(self) -> Box<SetExpr> {
            SetExpr::Update(self.into()).into()
        }
    }

    impl IntoSetExpr for Select {
        fn into_set_expr(self) -> Box<SetExpr> {
            SetExpr::Select(self.into()).into()
        }
    }

    impl IntoSetExpr for SetExpr {
        fn into_set_expr(self) -> Box<SetExpr> {
            self.into()
        }
    }
}

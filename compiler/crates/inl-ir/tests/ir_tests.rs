use inl_ir::{format_module, lower_program, verify_module};
use inl_lexer::Span;
use inl_parser::{
    Declaration, Expression, ExpressionKind, FunctionDeclaration, Literal, Program, Statement,
    StatementKind, TopLevelItem, TypeExpression, TypeKind,
};

fn span() -> Span {
    Span {
        start: 0,
        end: 1,
        line: 1,
        column: 1,
        end_line: 1,
        end_column: 2,
    }
}

#[test]
fn lowers_function_and_literal_return() {
    let int_ty = TypeExpression {
        kind: TypeKind::Named("Int".into()),
        span: span(),
    };
    let literal = Expression {
        kind: ExpressionKind::Literal(Literal::Integer("42".into())),
        span: span(),
    };
    let body = Statement {
        kind: StatementKind::Block {
            statements: vec![Statement {
                kind: StatementKind::Return(Some(literal)),
                span: span(),
            }],
        },
        span: span(),
    };
    let function = FunctionDeclaration {
        name: "answer".into(),
        parameters: vec![],
        return_type: Some(int_ty),
        body,
        span: span(),
    };
    let program = Program {
        items: vec![TopLevelItem::Declaration(Declaration::Function(Box::new(
            function,
        )))],
        span: Some(span()),
    };
    let module = lower_program(&program, "test").expect("lowering should succeed");
    verify_module(&module).expect("generated IR should verify");
    let printed = format_module(&module);
    assert!(printed.contains("func @answer"));
    assert!(printed.contains("ret %0"));
}

#[test]
fn empty_program_produces_empty_module() {
    let module = lower_program(
        &Program {
            items: vec![],
            span: None,
        },
        "empty",
    )
    .unwrap();
    assert!(module.functions.is_empty());
    assert!(verify_module(&module).is_ok());
}

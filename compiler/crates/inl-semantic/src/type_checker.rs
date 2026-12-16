use std::collections::HashMap;

use inl_parser::{
    AssignmentOperator, BinaryOperator, Declaration, Expression, ExpressionKind, Literal, Program,
    Statement, StatementKind, TopLevelItem, UnaryOperator,
};

use crate::{diagnostics::SemanticDiagnostic, type_system::SemanticType};

#[derive(Debug, Clone)]
struct FunctionSignature {
    parameters: Vec<SemanticType>,
    return_type: SemanticType,
}

#[derive(Debug, Default)]
pub struct TypeChecker {
    scopes: Vec<HashMap<String, SemanticType>>,
    functions: HashMap<String, FunctionSignature>,
    diagnostics: Vec<SemanticDiagnostic>,
    expected_return: Vec<SemanticType>,
    loop_depth: usize,
}

impl TypeChecker {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            ..Self::default()
        }
    }

    pub fn check(program: &Program) -> Vec<SemanticDiagnostic> {
        let mut checker = Self::new();
        checker.predeclare(program);
        for item in &program.items {
            match item {
                TopLevelItem::Declaration(Declaration::Variable(v)) => checker.check_variable(v),
                TopLevelItem::Declaration(Declaration::Function(f)) => checker.check_function(f),
                TopLevelItem::Declaration(Declaration::Class(c)) => {
                    for member in &c.members {
                        if let inl_parser::ClassMember::Method(m) = member {
                            checker.check_function(&m.function);
                        } else if let inl_parser::ClassMember::Property(p) = member
                            && let Some(init) = &p.initializer
                        {
                            let actual = checker.expression(init);
                            let expected = SemanticType::from_ast(&p.property_type);
                            checker.expect_type(
                                &expected,
                                &actual,
                                init.span,
                                "property initializer",
                            );
                        }
                    }
                }
                TopLevelItem::Statement(s) => checker.statement(s),
                _ => {}
            }
        }
        checker.diagnostics
    }

    fn predeclare(&mut self, program: &Program) {
        for item in &program.items {
            if let TopLevelItem::Declaration(Declaration::Function(f)) = item {
                self.functions.insert(
                    f.name.clone(),
                    FunctionSignature {
                        parameters: f
                            .parameters
                            .iter()
                            .map(|p| SemanticType::from_ast(&p.parameter_type))
                            .collect(),
                        return_type: f
                            .return_type
                            .as_ref()
                            .map(SemanticType::from_ast)
                            .unwrap_or(SemanticType::Unknown),
                    },
                );
            }
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }
    fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    fn declare(&mut self, name: &str, ty: SemanticType, span: inl_lexer::Span) {
        let scope = self
            .scopes
            .last_mut()
            .expect("type checker always has a root scope");
        if scope.contains_key(name) {
            self.diagnostics.push(SemanticDiagnostic::error(
                "INL-E2001",
                format!("Duplicate local binding '{}'", name),
                span,
            ));
        } else {
            scope.insert(name.to_owned(), ty);
        }
    }

    fn lookup(&self, name: &str) -> Option<SemanticType> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).cloned())
    }

    fn check_variable(&mut self, variable: &inl_parser::VariableDeclaration) {
        let annotated = variable
            .type_annotation
            .as_ref()
            .map(SemanticType::from_ast);
        let inferred = variable.initializer.as_ref().map(|e| self.expression(e));
        if let (Some(expected), Some(actual), Some(initializer)) = (
            annotated.as_ref(),
            inferred.as_ref(),
            variable.initializer.as_ref(),
        ) {
            self.expect_type(expected, actual, initializer.span, "variable initializer");
        }
        let ty = annotated.or(inferred).unwrap_or(SemanticType::Unknown);
        self.declare(&variable.name, ty, variable.span);
    }

    fn check_function(&mut self, function: &inl_parser::FunctionDeclaration) {
        self.push_scope();
        for parameter in &function.parameters {
            self.declare(
                &parameter.name,
                SemanticType::from_ast(&parameter.parameter_type),
                parameter.span,
            );
        }
        let return_type = function
            .return_type
            .as_ref()
            .map(SemanticType::from_ast)
            .unwrap_or(SemanticType::Unknown);
        self.expected_return.push(return_type.clone());
        self.statement(&function.body);
        self.expected_return.pop();
        if return_type != SemanticType::Unknown
            && return_type != SemanticType::Void
            && !definitely_returns(&function.body)
        {
            self.diagnostics.push(
                SemanticDiagnostic::error(
                    "INL-E2008",
                    format!(
                        "Function '{}' may finish without returning {}",
                        function.name, return_type
                    ),
                    function.span,
                )
                .with_note("Add a return statement on every reachable path."),
            );
        }
        self.pop_scope();
    }

    fn statement(&mut self, statement: &Statement) {
        match &statement.kind {
            StatementKind::Block { statements } => {
                self.push_scope();
                for item in statements {
                    self.statement(item);
                }
                self.pop_scope();
            }
            StatementKind::Variable(v) => self.check_variable(v),
            StatementKind::Expression(e) => {
                self.expression(e);
            }
            StatementKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let ty = self.expression(condition);
                self.expect_type(&SemanticType::Bool, &ty, condition.span, "if condition");
                self.statement(then_branch);
                if let Some(branch) = else_branch {
                    self.statement(branch);
                }
            }
            StatementKind::While { condition, body } => {
                let ty = self.expression(condition);
                self.expect_type(&SemanticType::Bool, &ty, condition.span, "while condition");
                self.loop_depth += 1;
                self.statement(body);
                self.loop_depth -= 1;
            }
            StatementKind::For {
                variable,
                iterable,
                body,
            } => {
                let iterable_ty = self.expression(iterable);
                let item_ty = match iterable_ty {
                    SemanticType::Array(inner) => *inner,
                    SemanticType::String => SemanticType::Char,
                    SemanticType::Unknown | SemanticType::Any => SemanticType::Unknown,
                    other => {
                        self.diagnostics.push(SemanticDiagnostic::error(
                            "INL-E2009",
                            format!("Type {} is not iterable", other),
                            iterable.span,
                        ));
                        SemanticType::Unknown
                    }
                };
                self.push_scope();
                self.declare(variable, item_ty, statement.span);
                self.loop_depth += 1;
                self.statement(body);
                self.loop_depth -= 1;
                self.pop_scope();
            }
            StatementKind::Return(value) => {
                let actual = value
                    .as_ref()
                    .map(|expression| self.expression(expression))
                    .unwrap_or(SemanticType::Void);

                if let Some(expected) = self.expected_return.last().cloned()
                    && expected != SemanticType::Unknown
                {
                    self.expect_type(
                        &expected,
                        &actual,
                        value
                            .as_ref()
                            .map(|expression| expression.span)
                            .unwrap_or(statement.span),
                        "return value",
                    );
                }
            }

            StatementKind::Break | StatementKind::Continue => {
                if self.loop_depth == 0 {
                    self.diagnostics.push(SemanticDiagnostic::error(
                        "INL-E2010",
                        "break/continue used outside a loop",
                        statement.span,
                    ));
                }
            }
            StatementKind::Throw(e) => {
                self.expression(e);
            }
        }
    }

    fn expression(&mut self, expression: &Expression) -> SemanticType {
        match &expression.kind {
            ExpressionKind::Literal(literal) => match literal {
                Literal::Integer(_) => SemanticType::Int,
                Literal::Float(_) => SemanticType::Float,
                Literal::String(_) => SemanticType::String,
                Literal::Character(_) => SemanticType::Char,
                Literal::Boolean(_) => SemanticType::Bool,
                Literal::Null => SemanticType::Null,
            },
            ExpressionKind::Identifier(name) => self
                .lookup(name)
                .or_else(|| {
                    self.functions.get(name).map(|sig| SemanticType::Function {
                        parameters: sig.parameters.clone(),
                        return_type: Box::new(sig.return_type.clone()),
                    })
                })
                .unwrap_or(SemanticType::Unknown),
            ExpressionKind::Unary { operator, operand } => {
                let ty = self.expression(operand);
                match operator {
                    UnaryOperator::Not => {
                        self.expect_type(
                            &SemanticType::Bool,
                            &ty,
                            operand.span,
                            "logical negation",
                        );
                        SemanticType::Bool
                    }
                    UnaryOperator::Positive
                    | UnaryOperator::Negative
                    | UnaryOperator::BitwiseNot => {
                        if !ty.is_numeric() && ty != SemanticType::Unknown {
                            self.diagnostics.push(SemanticDiagnostic::error(
                                "INL-E2002",
                                format!("Unary operator requires a numeric operand, found {}", ty),
                                expression.span,
                            ));
                        }
                        ty
                    }
                }
            }
            ExpressionKind::Binary {
                left,
                operator,
                right,
            } => {
                let lhs = self.expression(left);
                let rhs = self.expression(right);
                self.binary_type(*operator, &lhs, &rhs, expression.span)
            }
            ExpressionKind::Assignment {
                target,
                operator,
                value,
            } => {
                let target_ty = self.expression(target);
                let value_ty = self.expression(value);
                if !matches!(
                    &target.kind,
                    ExpressionKind::Identifier(_)
                        | ExpressionKind::MemberAccess { .. }
                        | ExpressionKind::Index { .. }
                ) {
                    self.diagnostics.push(SemanticDiagnostic::error(
                        "INL-E2003",
                        "Invalid assignment target",
                        target.span,
                    ));
                }
                if *operator != AssignmentOperator::Assign
                    && target_ty.is_numeric()
                    && !value_ty.is_numeric()
                {
                    self.diagnostics.push(SemanticDiagnostic::error(
                        "INL-E2004",
                        "Compound numeric assignment requires a numeric value",
                        value.span,
                    ));
                } else {
                    self.expect_type(&target_ty, &value_ty, value.span, "assignment");
                }
                target_ty
            }
            ExpressionKind::Call { callee, arguments } => {
                let name = match &callee.kind {
                    ExpressionKind::Identifier(n) => Some(n.as_str()),
                    _ => None,
                };
                let signature = name.and_then(|n| self.functions.get(n)).cloned();
                if let Some(sig) = signature {
                    if arguments.len() != sig.parameters.len() {
                        self.diagnostics.push(SemanticDiagnostic::error(
                            "INL-E2005",
                            format!(
                                "Function expects {} argument(s), received {}",
                                sig.parameters.len(),
                                arguments.len()
                            ),
                            expression.span,
                        ));
                    }
                    for (index, (arg, expected)) in
                        arguments.iter().zip(sig.parameters.iter()).enumerate()
                    {
                        let actual = self.expression(arg);
                        self.expect_type(
                            expected,
                            &actual,
                            arg.span,
                            &format!("argument {}", index + 1),
                        );
                    }
                    sig.return_type.clone()
                } else {
                    self.expression(callee);
                    SemanticType::Unknown
                }
            }
            ExpressionKind::MemberAccess { object, member: _ } => {
                self.expression(object);
                SemanticType::Unknown
            }
            ExpressionKind::Index { object, index } => {
                let object_ty = self.expression(object);
                let index_ty = self.expression(index);
                self.expect_type(&SemanticType::Int, &index_ty, index.span, "array index");
                match object_ty {
                    SemanticType::Array(inner) => *inner,
                    SemanticType::String => SemanticType::Char,
                    SemanticType::Unknown => SemanticType::Unknown,
                    other => {
                        self.diagnostics.push(SemanticDiagnostic::error(
                            "INL-E2006",
                            format!("Cannot index value of type {}", other),
                            object.span,
                        ));
                        SemanticType::Unknown
                    }
                }
            }
            ExpressionKind::Array(items) => {
                if items.is_empty() {
                    return SemanticType::Array(Box::new(SemanticType::Unknown));
                }
                let first = self.expression(&items[0]);
                for item in items.iter().skip(1) {
                    let current = self.expression(item);
                    self.expect_type(&first, &current, item.span, "array element");
                }
                SemanticType::Array(Box::new(first))
            }
            ExpressionKind::Tuple(items) => {
                SemanticType::Tuple(items.iter().map(|e| self.expression(e)).collect())
            }
            ExpressionKind::Propagation(inner) => self.expression(inner),
            ExpressionKind::StructInitializer { name, fields: _ } => {
                SemanticType::Named(name.clone())
            }
            ExpressionKind::TypeCast {
                expression: inner,
                target_type,
            } => {
                let source = self.expression(inner);
                let target = SemanticType::from_ast(target_type);
                if source != SemanticType::Unknown
                    && !source.compatible_with(&target)
                    && !target.compatible_with(&source)
                {
                    self.diagnostics.push(SemanticDiagnostic::error(
                        "INL-E2007",
                        format!("Invalid cast from {} to {}", source, target),
                        expression.span,
                    ));
                }
                target
            }
        }
    }

    fn binary_type(
        &mut self,
        op: BinaryOperator,
        left: &SemanticType,
        right: &SemanticType,
        span: inl_lexer::Span,
    ) -> SemanticType {
        use BinaryOperator::*;
        match op {
            Add if *left == SemanticType::String && *right == SemanticType::String => {
                SemanticType::String
            }
            Add | Subtract | Multiply | Divide | Remainder => {
                if left.is_numeric() && right.is_numeric() {
                    SemanticType::promote_numeric(left, right)
                } else {
                    self.type_error("Arithmetic operator requires numeric operands", span);
                    SemanticType::Unknown
                }
            }
            Less | Greater | LessEqual | GreaterEqual => {
                if (left.is_numeric() && right.is_numeric()) || left == right {
                    SemanticType::Bool
                } else {
                    self.type_error("Comparison operands have incompatible types", span);
                    SemanticType::Bool
                }
            }
            Equal | NotEqual => {
                if !left.compatible_with(right) && !right.compatible_with(left) {
                    self.type_error("Equality operands have incompatible types", span);
                }
                SemanticType::Bool
            }
            And | Or => {
                self.expect_type(&SemanticType::Bool, left, span, "logical operator");
                self.expect_type(&SemanticType::Bool, right, span, "logical operator");
                SemanticType::Bool
            }
            BitwiseAnd | BitwiseOr | BitwiseXor | ShiftLeft | ShiftRight => {
                if left.is_integer() && right.is_integer() {
                    SemanticType::promote_numeric(left, right)
                } else {
                    self.type_error("Bitwise operators require integer operands", span);
                    SemanticType::Unknown
                }
            }
            Range | RangeInclusive => {
                if left.is_integer() && right.is_integer() {
                    SemanticType::Named("Range".into())
                } else {
                    self.type_error("Range bounds must be integers", span);
                    SemanticType::Unknown
                }
            }
        }
    }

    fn expect_type(
        &mut self,
        expected: &SemanticType,
        actual: &SemanticType,
        span: inl_lexer::Span,
        context: &str,
    ) {
        if !actual.compatible_with(expected) {
            self.diagnostics.push(SemanticDiagnostic::error(
                "INL-E2000",
                format!(
                    "Type mismatch in {}: expected {}, found {}",
                    context, expected, actual
                ),
                span,
            ));
        }
    }

    fn type_error(&mut self, message: &str, span: inl_lexer::Span) {
        self.diagnostics
            .push(SemanticDiagnostic::error("INL-E2002", message, span));
    }
}

fn definitely_returns(statement: &Statement) -> bool {
    match &statement.kind {
        StatementKind::Return(_) | StatementKind::Throw(_) => true,
        StatementKind::Block { statements } => statements.iter().any(definitely_returns),
        StatementKind::If {
            then_branch,
            else_branch: Some(else_branch),
            ..
        } => definitely_returns(then_branch) && definitely_returns(else_branch),
        _ => false,
    }
}

use inl_parser::{
    ClassMember, Declaration, Expression, ExpressionKind, FunctionDeclaration, Mutability, Program,
    Statement, StatementKind, TopLevelItem, VariableDeclaration,
};

use crate::{
    diagnostics::SemanticDiagnostic,
    symbol::{Symbol, SymbolKind},
    symbol_table::{SymbolTable, SymbolTableError},
};

#[derive(Debug, Clone)]
pub struct SemanticResult {
    pub symbol_table: SymbolTable,
    pub diagnostics: Vec<SemanticDiagnostic>,
}

impl SemanticResult {
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == crate::diagnostics::DiagnosticSeverity::Error)
    }
}

#[derive(Debug, Default)]
pub struct SemanticAnalyzer {
    symbol_table: SymbolTable,
    diagnostics: Vec<SemanticDiagnostic>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn analyze(mut self, program: &Program) -> SemanticResult {
        // Predeclare top-level names to support forward references and recursion.
        for item in &program.items {
            if let TopLevelItem::Declaration(declaration) = item {
                self.register_declaration(declaration);
            }
        }

        // Analyze initializers and executable bodies after registration.
        for item in &program.items {
            match item {
                TopLevelItem::Declaration(Declaration::Variable(variable)) => {
                    if let Some(initializer) = &variable.initializer {
                        self.analyze_expression(initializer);
                    }
                    if let Some(ty) = &variable.type_annotation {
                        self.analyze_type(ty);
                    }
                }
                TopLevelItem::Declaration(Declaration::Function(function)) => {
                    self.analyze_function(function);
                }
                TopLevelItem::Declaration(Declaration::Class(class)) => {
                    self.analyze_class(class);
                }
                TopLevelItem::Declaration(
                    Declaration::Struct(_) | Declaration::Enum(_) | Declaration::Interface(_),
                ) => {}
                TopLevelItem::Statement(statement) => self.analyze_statement(statement),
            }
        }

        self.diagnostics
            .extend(crate::type_checker::TypeChecker::check(program));
        self.diagnostics
            .extend(crate::control_flow::analyze_control_flow(program));
        self.diagnostics
            .extend(crate::object_model::analyze_object_model(program));
        self.diagnostics
            .extend(crate::module_analysis::analyze_modules(program));

        SemanticResult {
            symbol_table: self.symbol_table,
            diagnostics: self.diagnostics,
        }
    }

    pub fn analyze_program(program: &Program) -> SemanticResult {
        Self::new().analyze(program)
    }

    fn register_declaration(&mut self, declaration: &Declaration) {
        let symbol = match declaration {
            Declaration::Variable(variable) => self.symbol_for_variable(variable),
            Declaration::Function(function) => Symbol::new(
                function.name.clone(),
                SymbolKind::Function,
                function.span,
                None,
                None,
            ),
            Declaration::Struct(item) => {
                Symbol::new(item.name.clone(), SymbolKind::Struct, item.span, None, None)
            }
            Declaration::Enum(item) => {
                Symbol::new(item.name.clone(), SymbolKind::Enum, item.span, None, None)
            }
            Declaration::Class(item) => {
                Symbol::new(item.name.clone(), SymbolKind::Class, item.span, None, None)
            }
            Declaration::Interface(item) => Symbol::new(
                item.name.clone(),
                SymbolKind::Interface,
                item.span,
                None,
                None,
            ),
        };
        self.declare_symbol(symbol);
    }

    fn symbol_for_variable(&self, variable: &VariableDeclaration) -> Symbol {
        let kind = if variable.mutability == Mutability::Constant {
            SymbolKind::Constant
        } else {
            SymbolKind::Variable
        };
        Symbol::new(
            variable.name.clone(),
            kind,
            variable.span,
            variable.type_annotation.clone(),
            Some(variable.mutability),
        )
    }

    fn declare_symbol(&mut self, symbol: Symbol) {
        if let Err(SymbolTableError::DuplicateDeclaration {
            name,
            previous_span,
        }) = self.symbol_table.declare(symbol.clone())
        {
            self.diagnostics.push(
                SemanticDiagnostic::error(
                    "INL-E1001",
                    format!("Duplicate declaration of '{}'", name),
                    symbol.declaration_span,
                )
                .with_related_span(previous_span)
                .with_note("The name was already declared in this scope."),
            );
        }
    }

    fn analyze_function(&mut self, function: &FunctionDeclaration) {
        self.symbol_table.enter_scope(Some(function.span));
        for parameter in &function.parameters {
            self.analyze_type(&parameter.parameter_type);
            self.declare_symbol(Symbol::new(
                parameter.name.clone(),
                SymbolKind::Parameter,
                parameter.span,
                Some(parameter.parameter_type.clone()),
                None,
            ));
        }
        if let Some(return_type) = &function.return_type {
            self.analyze_type(return_type);
        }
        self.analyze_statement(&function.body);
        let _ = self.symbol_table.exit_scope();
    }

    fn analyze_class(&mut self, class: &inl_parser::ClassDeclaration) {
        self.symbol_table.enter_scope(Some(class.span));
        // Register all members before checking method bodies, enabling member forward references.
        for member in &class.members {
            match member {
                ClassMember::Property(property) => self.declare_symbol(Symbol::new(
                    property.name.clone(),
                    SymbolKind::Property,
                    property.span,
                    Some(property.property_type.clone()),
                    None,
                )),
                ClassMember::Method(method) => self.declare_symbol(Symbol::new(
                    method.function.name.clone(),
                    SymbolKind::Method,
                    method.span,
                    None,
                    None,
                )),
            }
        }
        for member in &class.members {
            if let ClassMember::Method(method) = member {
                self.analyze_function(&method.function);
            } else if let ClassMember::Property(property) = member
                && let Some(initializer) = &property.initializer
            {
                self.analyze_expression(initializer);
            }
        }
        let _ = self.symbol_table.exit_scope();
    }

    fn analyze_statement(&mut self, statement: &Statement) {
        match &statement.kind {
            StatementKind::Block { statements } => {
                self.symbol_table.enter_scope(Some(statement.span));
                for nested in statements {
                    self.analyze_statement(nested);
                }
                let _ = self.symbol_table.exit_scope();
            }
            StatementKind::Variable(variable) => {
                // Initializers are evaluated before the new binding enters scope.
                if let Some(initializer) = &variable.initializer {
                    self.analyze_expression(initializer);
                }
                if let Some(ty) = &variable.type_annotation {
                    self.analyze_type(ty);
                }
                let symbol = self.symbol_for_variable(variable);
                self.declare_symbol(symbol);
            }
            StatementKind::Expression(expression) => self.analyze_expression(expression),
            StatementKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.analyze_expression(condition);
                self.analyze_statement(then_branch);
                if let Some(branch) = else_branch {
                    self.analyze_statement(branch);
                }
            }
            StatementKind::While { condition, body } => {
                self.analyze_expression(condition);
                self.symbol_table.enter_scope(Some(statement.span));
                self.analyze_statement(body);
                let _ = self.symbol_table.exit_scope();
            }
            StatementKind::For {
                variable,
                iterable,
                body,
            } => {
                self.analyze_expression(iterable);
                self.symbol_table.enter_scope(Some(statement.span));
                self.declare_symbol(Symbol::new(
                    variable.clone(),
                    SymbolKind::LoopVariable,
                    statement.span,
                    None,
                    Some(Mutability::Immutable),
                ));
                self.analyze_statement(body);
                let _ = self.symbol_table.exit_scope();
            }
            StatementKind::Return(value) => {
                if let Some(expression) = value {
                    self.analyze_expression(expression);
                }
            }
            StatementKind::Throw(expression) => self.analyze_expression(expression),
            StatementKind::Break | StatementKind::Continue => {}
        }
    }

    fn analyze_expression(&mut self, expression: &Expression) {
        match &expression.kind {
            ExpressionKind::Literal(_) => {}
            ExpressionKind::Identifier(name) => self.resolve_identifier(name, expression.span),
            ExpressionKind::Unary { operator, operand } => {
                let _ = operator;
                self.analyze_expression(operand);
            }
            ExpressionKind::Binary {
                left,
                operator,
                right,
            } => {
                let _ = operator;
                self.analyze_expression(left);
                self.analyze_expression(right);
            }
            ExpressionKind::Assignment {
                target,
                operator,
                value,
            } => {
                let _ = operator;
                self.analyze_expression(target);
                self.analyze_expression(value);
            }
            ExpressionKind::Call { callee, arguments } => {
                self.analyze_expression(callee);
                for argument in arguments {
                    self.analyze_expression(argument);
                }
            }
            ExpressionKind::MemberAccess { object, member: _ } => self.analyze_expression(object),
            ExpressionKind::Index { object, index } => {
                self.analyze_expression(object);
                self.analyze_expression(index);
            }
            ExpressionKind::Array(elements) | ExpressionKind::Tuple(elements) => {
                for element in elements {
                    self.analyze_expression(element);
                }
            }
            ExpressionKind::Propagation(inner) => self.analyze_expression(inner),
            ExpressionKind::StructInitializer { name, fields } => {
                self.resolve_type_name(
                    name,
                    expression.span,
                    &[SymbolKind::Struct, SymbolKind::Class],
                );
                for (_, value) in fields {
                    self.analyze_expression(value);
                }
            }
            ExpressionKind::TypeCast {
                expression: inner,
                target_type,
            } => {
                self.analyze_expression(inner);
                self.analyze_type(target_type);
            }
        }
    }

    fn resolve_identifier(&mut self, name: &str, span: inl_lexer::Span) {
        if self.symbol_table.resolve(name).is_none() {
            self.diagnostics.push(
                SemanticDiagnostic::error(
                    "INL-E1002",
                    format!("Undefined identifier '{}'", name),
                    span,
                )
                .with_note("Declare the name before using it, or check its spelling and scope."),
            );
        }
    }

    fn resolve_type_name(&mut self, name: &str, span: inl_lexer::Span, expected: &[SymbolKind]) {
        if let Some(symbol) = self.symbol_table.resolve(name) {
            if !expected.contains(&symbol.kind) {
                self.diagnostics.push(SemanticDiagnostic::error(
                    "INL-E1003",
                    format!("'{}' is not a valid type for this expression", name),
                    span,
                ));
            }
        } else {
            self.diagnostics.push(SemanticDiagnostic::error(
                "INL-E1004",
                format!("Unknown type '{}'", name),
                span,
            ));
        }
    }

    fn analyze_type(&mut self, ty: &inl_parser::TypeExpression) {
        use inl_parser::TypeKind;
        match &ty.kind {
            TypeKind::Named(name) => {
                if !is_builtin_type(name) && self.symbol_table.resolve(name).is_none() {
                    self.diagnostics.push(SemanticDiagnostic::error(
                        "INL-E1004",
                        format!("Unknown type '{}'", name),
                        ty.span,
                    ));
                }
            }
            TypeKind::Generic { name, arguments } => {
                if !is_builtin_type(name) && self.symbol_table.resolve(name).is_none() {
                    self.diagnostics.push(SemanticDiagnostic::error(
                        "INL-E1004",
                        format!("Unknown type '{}'", name),
                        ty.span,
                    ));
                }
                for argument in arguments {
                    self.analyze_type(argument);
                }
            }
            TypeKind::Array(inner) => self.analyze_type(inner),
            TypeKind::Tuple(items) => {
                for item in items {
                    self.analyze_type(item);
                }
            }
            TypeKind::Function {
                parameters,
                return_type,
            } => {
                for parameter in parameters {
                    self.analyze_type(parameter);
                }
                self.analyze_type(return_type);
            }
        }
    }
}

fn is_builtin_type(name: &str) -> bool {
    matches!(
        name,
        "Int"
            | "I8"
            | "I16"
            | "I32"
            | "I64"
            | "U8"
            | "U16"
            | "U32"
            | "U64"
            | "Float"
            | "F32"
            | "F64"
            | "Bool"
            | "String"
            | "Char"
            | "Void"
            | "Unit"
            | "Any"
            | "Never"
            | "Null"
    )
}

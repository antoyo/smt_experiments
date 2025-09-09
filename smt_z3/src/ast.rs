use std::rc::Rc;

#[derive(Clone, Copy)]
pub enum TypeKind {
    Int,
}

#[derive(Clone)]
pub enum Type {
    Builtin(TypeKind),
    Constrained {
        base: Box<Type>,
        constraints: Rc<dyn Fn(z3::ast::Int) -> z3::ast::Bool>,
    },
}

pub struct Param {
    pub name: String,
    pub typ: Type,
}

pub struct Function {
    pub body: Vec<Statement>,
    pub parameters: Vec<Param>,
    pub return_type: Type,
}

#[derive(Clone, Copy)]
pub enum Operator {
    Minus,
    Plus,
    Times,
}

#[derive(Clone, Copy)]
pub enum LogicalOperator {
    Less,
}

pub enum Expr {
    BinaryOp {
        left: Box<Expr>,
        operator: Operator,
        right: Box<Expr>,
    },
    Comparison {
        left: Box<Expr>,
        operator: LogicalOperator,
        right: Box<Expr>,
    },
    Int(i64),
    Ternary {
        condition: Box<Expr>,
        then_value: Box<Expr>,
        else_value: Box<Expr>,
    },
    Var(String),
}

pub enum Statement {
    Return(Expr),
}

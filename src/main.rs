use std::rc::Rc;

use crate::ast::{Expr, Function, Operator, Param, Statement, Type, TypeKind};
use crate::checker::check_function;

mod ast;
mod checker;

fn main() {
    let nat = Type {
        kind: TypeKind::Int,
        constraints: Some(Rc::new(|n: z3::ast::Int| n.ge(0))),
    };
    let posint = Type {
        kind: TypeKind::Int,
        constraints: Some(Rc::new(|n: z3::ast::Int| n.gt(0))),
    };
    let even = Type {
        kind: TypeKind::Int,
        constraints: Some(Rc::new(|n: z3::ast::Int| n.modulo(2).eq(0))),
    };

    let return_value = Expr::BinaryOp {
        left: Box::new(Expr::Var("n".to_string())),
        operator: Operator::Plus,
        right: Box::new(Expr::Int(1)),
    };
    let succ = Function {
        body: vec![
            Statement::Return(return_value),
        ],
        parameters: vec![Param {
            name: "n".to_string(),
            typ: nat,
        }],
        return_type: posint,
    };

    let return_value = Expr::BinaryOp {
        left: Box::new(Expr::Var("n".to_string())),
        operator: Operator::Plus,
        right: Box::new(Expr::Int(2)),
    };
    let plus2 = Function {
        body: vec![
            Statement::Return(return_value),
        ],
        parameters: vec![Param {
            name: "n".to_string(),
            typ: even.clone(),
        }],
        return_type: even,
    };

    check_function(&succ);
    check_function(&plus2);
}

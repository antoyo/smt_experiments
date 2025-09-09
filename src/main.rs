use std::rc::Rc;

use crate::ast::{Expr, Function, Operator, Param, Statement, Type, TypeKind};
use crate::checker::check_function;

mod ast;
mod checker;

fn main() {
    let int = Type::Builtin(TypeKind::Int);
    let nat = Type::Constrained {
        base: Box::new(int.clone()),
        constraints: Rc::new(|n: z3::ast::Int| n.ge(0)),
    };
    let posint = Type::Constrained {
        base: Box::new(int.clone()),
        constraints: Rc::new(|n: z3::ast::Int| n.gt(0)),
    };
    let posnat = Type::Constrained {
        base: Box::new(int.clone()),
        constraints: Rc::new(|n: z3::ast::Int| n.gt(0)),
    };
    let even = Type::Constrained {
        base: Box::new(int.clone()),
        constraints: Rc::new(|n: z3::ast::Int| n.modulo(2).eq(0)),
    };
    let odd = Type::Constrained {
        base: Box::new(int.clone()),
        constraints: Rc::new(|n: z3::ast::Int| n.modulo(2).eq(1)),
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
        return_type: even.clone(),
    };

    let return_value = Expr::BinaryOp {
        left: Box::new(Expr::Var("o1".to_string())),
        operator: Operator::Plus,
        right: Box::new(Expr::Var("o2".to_string())),
    };
    let plus_odd = Function {
        body: vec![
            Statement::Return(return_value),
        ],
        parameters: vec![
            Param {
                name: "o1".to_string(),
                typ: odd.clone(),
            },
            Param {
                name: "o2".to_string(),
                typ: odd.clone(),
            },
        ],
        return_type: even.clone(),
    };

    check_function(&succ); // ok
    check_function(&plus2); // ok
    check_function(&plus_odd); // ok

    let return_value = Expr::BinaryOp {
        left: Box::new(Expr::Var("n".to_string())),
        operator: Operator::Minus,
        right: Box::new(Expr::Int(1)),
    };
    let incorrect = Function {
        body: vec![
            Statement::Return(return_value),
        ],
        parameters: vec![
            Param {
                name: "n".to_string(),
                typ: int,
            },
        ],
        return_type: posnat.clone(),
    };

    check_function(&incorrect); // failed to verify
}

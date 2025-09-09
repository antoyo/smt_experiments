use std::collections::HashMap;

use z3::ast::Ast;
use z3::{SatResult, Symbol};

use crate::ast::{Expr, Function, LogicalOperator, Operator, Statement, Type, TypeKind};

struct Visitor {
    constraints: z3::ast::Bool,
    context: HashMap<String, z3::ast::Int>,
    symbol_index: u32,
    return_type: Option<Type>,
}

impl Visitor {
    fn new() -> Self {
        Self {
            constraints: z3::ast::Bool::from_bool(true),
            context: HashMap::new(),
            symbol_index: 0,
            return_type: None,
        }
    }

    fn function(&mut self, function: &Function) {
        for param in &function.parameters {
            let (z3_var, constraints) = self.gen_type_constraints(&param.typ);
            self.context.insert(param.name.clone(), z3_var);
            self.constraints = z3::ast::Bool::and(&[constraints, self.constraints.clone()]);
        }
        self.return_type = Some(function.return_type.clone());
        for statement in &function.body {
            self.statement(statement);
        }
    }

    fn statement(&mut self, statement: &Statement) {
        match statement {
            Statement::Return(expr) => {
                let expr_visitor = ExprToZ3::new(&self.context);
                let expr = expr_visitor.to_z3(expr).as_int().expect("return expression");
                let return_type =
                    match self.return_type {
                        Some(ref return_type) => return_type.clone(),
                        None => unreachable!("Return type should be set in function"),
                    };

                let (var, new_constraints) = self.gen_type_constraints(&return_type);
                let current_constraints = self.constraints.simplify();
                let new_constraints = new_constraints.substitute(&[(&var, &expr)]);
                self.constraints = z3::ast::Bool::implies(&current_constraints, new_constraints);
            },
        }
    }

    fn gen_symbol(&mut self) -> Symbol {
        let symbol = Symbol::Int(self.symbol_index);
        self.symbol_index += 1;
        symbol
    }

    fn gen_type_constraints(&mut self, typ: &Type) -> (z3::ast::Int, z3::ast::Bool) {
        match *typ {
            Type::Constrained { ref base, ref constraints } => {
                let (z3_var, base_constraints) = self.gen_type_constraints(base);
                let constraints = constraints(z3_var.clone());
                let constraints = z3::ast::Bool::and(&[constraints, base_constraints]);
                (z3_var, constraints.simplify())
            },
            Type::Builtin(type_kind) => {
                let z3_var = self.gen_type_kind_constraints(type_kind);
                (z3_var, z3::ast::Bool::from_bool(true))
            },
        }
    }

    fn gen_type_kind_constraints(&mut self, type_kind: TypeKind) -> z3::ast::Int {
        match type_kind {
            TypeKind::Int => z3::ast::Int::new_const(self.gen_symbol()),
        }
    }
}

struct ExprToZ3<'a> {
    context: &'a HashMap<String, z3::ast::Int>
}

impl<'a> ExprToZ3<'a> {
    fn new(context: &'a HashMap<String, z3::ast::Int>) -> Self {
        Self {
            context,
        }
    }

    fn to_z3(&self, expr: &Expr) -> z3::ast::Dynamic {
        match *expr {
            Expr::BinaryOp { ref left, operator, ref right } => {
                let left = self.to_z3(left).as_int().expect("left");
                let right = self.to_z3(right).as_int().expect("right");
                let int =
                    match operator {
                        Operator::Minus => {
                            z3::ast::Int::sub(&[left, right])
                        },
                        Operator::Plus => {
                            z3::ast::Int::add(&[left, right])
                        },
                        Operator::Times => {
                            z3::ast::Int::mul(&[left, right])
                        },
                    };
                int.into()
            },
            Expr::Int(value) => {
                z3::ast::Int::from_i64(value).into()
            },
            Expr::Var(ref name) => {
                match self.context.get(name) {
                    Some(node) => node.clone().into(),
                    None => panic!("Undefined variable {}", name),
                }
            },
            Expr::Comparison { ref left, operator, ref right } => {
                let left = self.to_z3(left).as_int().expect("left");
                let right = self.to_z3(right).as_int().expect("right");
                let result =
                    match operator {
                        LogicalOperator::Less => {
                            left.lt(right)
                        },
                    };
                result.into()
            },
            Expr::Ternary { ref condition, ref then_value, ref else_value } => {
                let condition = self.to_z3(condition).as_bool().expect("condition");
                let then_value = self.to_z3(then_value);
                let else_value = self.to_z3(else_value);
                // Ternary is Bool::ite (for if-then-else).
                condition.ite(&then_value, &else_value)
            },
        }
    }
}

fn prove(constraints: z3::ast::Bool) -> SatResult {
    let solver = z3::Solver::new();
    solver.assert(constraints.not());
    solver.check()
}

pub fn check_function(function: &Function) {
    let mut visitor = Visitor::new();
    visitor.function(function);
    if prove(visitor.constraints) == SatResult::Unsat {
        println!("Ok");
    }
    else {
        println!("Failed to verify");
    }
}

use std::collections::HashMap;
use crate::ast::*;

pub struct TypeChecker {
    functions: HashMap<String, (Vec<Type>, Type)>,
    scopes: Vec<HashMap<String, Type>>,
}

impl TypeChecker {
    pub fn new() -> Self {
        let mut functions = HashMap::new();
        // Встроенные системные функции Wel+
        functions.insert("cpu_cores".to_string(), (vec![], Type::Int));
        functions.insert("clock_ms".to_string(), (vec![], Type::Int));
        functions.insert(
            "run_on_core".to_string(),
            (vec![Type::Int, Type::Str], Type::Int),
        );

        Self {
            functions,
            scopes: Vec::new(),
        }
    }

    pub fn check_program(&mut self, program: &Program) -> Result<(), String> {
        for func in &program.functions {
            if self.functions.contains_key(&func.name) {
                return Err(format!("Повторное объявление функции '{}'", func.name));
            }
            let param_types: Vec<Type> = func.params.iter().map(|p| p.ty.clone()).collect();
            self.functions
                .insert(func.name.clone(), (param_types, func.ret_type.clone()));
        }

        if !self.functions.contains_key("main") {
            return Err("В программе отсутствует точка входа fn main()".to_string());
        }

        for func in &program.functions {
            self.check_function(func)?;
        }

        Ok(())
    }

    fn check_function(&mut self, func: &Function) -> Result<(), String> {
        self.scopes.clear();
        self.push_scope();

        for param in &func.params {
            self.insert_var(&param.name, param.ty.clone())?;
        }

        for stmt in &func.body {
            self.check_stmt(stmt, &func.ret_type)?;
        }

        self.pop_scope();
        Ok(())
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn insert_var(&mut self, name: &str, ty: Type) -> Result<(), String> {
        if let Some(scope) = self.scopes.last_mut() {
            if scope.contains_key(name) {
                return Err(format!("Переменная '{}' уже объявлена в этой области видимости", name));
            }
            scope.insert(name.to_string(), ty);
        }
        Ok(())
    }

    fn lookup_var(&self, name: &str) -> Option<Type> {
        for scope in self.scopes.iter().rev() {
            if let Some(ty) = scope.get(name) {
                return Some(ty.clone());
            }
        }
        None
    }

    fn check_stmt(&mut self, stmt: &Stmt, expected_ret: &Type) -> Result<(), String> {
        match stmt {
            Stmt::Let { name, ty, value } => {
                let val_ty = self.check_expr(value)?;
                if &val_ty != ty {
                    return Err(format!(
                        "Несовпадение типов при объявлении '{}': ожидался {:?}, получен {:?}",
                        name, ty, val_ty
                    ));
                }
                self.insert_var(name, ty.clone())?;
                Ok(())
            }
            Stmt::Assign { name, value } => {
                let var_ty = self
                    .lookup_var(name)
                    .ok_or_else(|| format!("Присваивание необъявленной переменной '{}'", name))?;
                let val_ty = self.check_expr(value)?;
                if var_ty != val_ty {
                    return Err(format!(
                        "Несовпадение типов при присваивании '{}': ожидался {:?}, получен {:?}",
                        name, var_ty, val_ty
                    ));
                }
                Ok(())
            }
            Stmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let cond_ty = self.check_expr(cond)?;
                if cond_ty != Type::Bool {
                    return Err(format!(
                        "Условие в 'if' должно иметь тип Bool, получен {:?}",
                        cond_ty
                    ));
                }
                self.push_scope();
                for s in then_branch {
                    self.check_stmt(s, expected_ret)?;
                }
                self.pop_scope();

                if let Some(eb) = else_branch {
                    self.push_scope();
                    for s in eb {
                        self.check_stmt(s, expected_ret)?;
                    }
                    self.pop_scope();
                }
                Ok(())
            }
            Stmt::While { cond, body } => {
                let cond_ty = self.check_expr(cond)?;
                if cond_ty != Type::Bool {
                    return Err(format!(
                        "Условие в 'while' должно иметь тип Bool, получен {:?}",
                        cond_ty
                    ));
                }
                self.push_scope();
                for s in body {
                    self.check_stmt(s, expected_ret)?;
                }
                self.pop_scope();
                Ok(())
            }
            Stmt::Return(Some(expr)) => {
                let ret_ty = self.check_expr(expr)?;
                if &ret_ty != expected_ret {
                    return Err(format!(
                        "Неверный тип возврата: функция ожидает {:?}, но возвращает {:?}",
                        expected_ret, ret_ty
                    ));
                }
                Ok(())
            }
            Stmt::Return(None) => Ok(()),
            Stmt::ExprStmt(expr) => {
                self.check_expr(expr)?;
                Ok(())
            }
        }
    }

    fn check_expr(&mut self, expr: &Expr) -> Result<Type, String> {
        match expr {
            Expr::IntLit(_) => Ok(Type::Int),
            Expr::FloatLit(_) => Ok(Type::Float),
            Expr::StrLit(_) => Ok(Type::Str),
            Expr::BoolLit(_) => Ok(Type::Bool),
            Expr::Ident(name) => self
                .lookup_var(name)
                .ok_or_else(|| format!("Использование необъявленной переменной '{}'", name)),
            Expr::Binary { left, op, right } => {
                let l_ty = self.check_expr(left)?;
                let r_ty = self.check_expr(right)?;
                if l_ty != r_ty {
                    return Err(format!(
                        "Нельзя применить оператор {:?} к разным типам: {:?} и {:?}",
                        op, l_ty, r_ty
                    ));
                }
                match op {
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => {
                        if l_ty == Type::Int || l_ty == Type::Float {
                            Ok(l_ty)
                        } else {
                            Err(format!("Арифметика не поддерживается для типа {:?}", l_ty))
                        }
                    }
                    BinOp::Eq | BinOp::NotEq => Ok(Type::Bool),
                    BinOp::Lt | BinOp::Gt | BinOp::LtEq | BinOp::GtEq => {
                        if l_ty == Type::Int || l_ty == Type::Float {
                            Ok(Type::Bool)
                        } else {
                            Err(format!("Сравнение не поддерживается для типа {:?}", l_ty))
                        }
                    }
                }
            }
            Expr::Call { callee, args } => {
                if callee == "print" {
                    for arg in args {
                        self.check_expr(arg)?;
                    }
                    return Ok(Type::Int);
                }

                let (param_types, ret_type) = self
                    .functions
                    .get(callee)
                    .cloned()
                    .ok_or_else(|| format!("Вызов неизвестной функции '{}'", callee))?;

                if args.len() != param_types.len() {
                    return Err(format!(
                        "Функция '{}' ожидает {} аргум., передано {}",
                        callee,
                        param_types.len(),
                        args.len()
                    ));
                }

                for (i, arg) in args.iter().enumerate() {
                    let arg_ty = self.check_expr(arg)?;
                    if arg_ty != param_types[i] {
                        return Err(format!(
                            "Аргумент #{} функции '{}': ожидался {:?}, получен {:?}",
                            i + 1,
                            callee,
                            param_types[i],
                            arg_ty
                        ));
                    }
                }

                Ok(ret_type)
            }
        }
    }
}

use crate::ast::*;

pub struct IrGenerator {
    out: String,
    temp_counter: usize,
    label_counter: usize,
}

impl IrGenerator {
    pub fn new() -> Self {
        Self {
            out: String::new(),
            temp_counter: 0,
            label_counter: 0,
        }
    }

    fn new_temp(&mut self) -> String {
        let t = format!("%t{}", self.temp_counter);
        self.temp_counter += 1;
        t
    }

    fn new_label(&mut self) -> String {
        let l = format!("L{}", self.label_counter);
        self.label_counter += 1;
        l
    }

    fn type_str(ty: &Type) -> String {
        match ty {
            Type::Int => "int".to_string(),
            Type::Float => "float".to_string(),
            Type::Str => "str".to_string(),
            Type::Bool => "bool".to_string(),
            Type::Custom(s) => s.clone(),
        }
    }

    pub fn generate(&mut self, program: &Program) -> String {
        for s in &program.structs {
            let fields: Vec<String> = s
                .fields
                .iter()
                .map(|f| format!("{}:{}", f.name, Self::type_str(&f.ty)))
                .collect();
            self.out.push_str(&format!("STRUCT {} {{ {} }}\n", s.name, fields.join(", ")));
        }

        if !program.structs.is_empty() {
            self.out.push('\n');
        }

        for func in &program.functions {
            self.gen_function(func);
        }

        self.out.clone()
    }

    fn gen_function(&mut self, func: &Function) {
        let params: Vec<String> = func
            .params
            .iter()
            .map(|p| format!("{}:{}", p.name, Self::type_str(&p.ty)))
            .collect();
        self.out.push_str(&format!(
            "FUNC {}({}) -> {}\n",
            func.name,
            params.join(", "),
            Self::type_str(&func.ret_type)
        ));

        for stmt in &func.body {
            self.gen_stmt(stmt);
        }

        self.out.push_str("END_FUNC\n\n");
    }

    fn gen_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let { name, value, .. } | Stmt::Assign { name, value } => {
                let reg = self.gen_expr(value);
                self.out.push_str(&format!("  STORE {}, {}\n", name, reg));
            }
            Stmt::If { cond, then_branch, else_branch } => {
                let cond_reg = self.gen_expr(cond);
                let else_label = self.new_label();
                let end_label = self.new_label();

                self.out.push_str(&format!("  JMP_IF_FALSE {}, {}\n", cond_reg, else_label));
                for s in then_branch {
                    self.gen_stmt(s);
                }
                self.out.push_str(&format!("  JMP {}\n", end_label));
                self.out.push_str(&format!("LABEL {}\n", else_label));
                if let Some(eb) = else_branch {
                    for s in eb {
                        self.gen_stmt(s);
                    }
                }
                self.out.push_str(&format!("LABEL {}\n", end_label));
            }
            Stmt::While { cond, body } => {
                let start_label = self.new_label();
                let end_label = self.new_label();

                self.out.push_str(&format!("LABEL {}\n", start_label));
                let cond_reg = self.gen_expr(cond);
                self.out.push_str(&format!("  JMP_IF_FALSE {}, {}\n", cond_reg, end_label));
                for s in body {
                    self.gen_stmt(s);
                }
                self.out.push_str(&format!("  JMP {}\n", start_label));
                self.out.push_str(&format!("LABEL {}\n", end_label));
            }
            Stmt::Return(Some(expr)) => {
                let reg = self.gen_expr(expr);
                self.out.push_str(&format!("  RET {}\n", reg));
            }
            Stmt::Return(None) => {
                self.out.push_str("  RET void\n");
            }
            Stmt::ExprStmt(expr) => {
                self.gen_expr(expr);
            }
        }
    }

    fn gen_expr(&mut self, expr: &Expr) -> String {
        match expr {
            Expr::IntLit(v) => {
                let t = self.new_temp();
                self.out.push_str(&format!("  CONST_INT {}, {}\n", t, v));
                t
            }
            Expr::FloatLit(v) => {
                let t = self.new_temp();
                self.out.push_str(&format!("  CONST_FLOAT {}, {}\n", t, v));
                t
            }
            Expr::StrLit(s) => {
                let t = self.new_temp();
                self.out.push_str(&format!("  CONST_STR {}, \"{}\"\n", t, s));
                t
            }
            Expr::BoolLit(b) => {
                let t = self.new_temp();
                self.out.push_str(&format!("  CONST_BOOL {}, {}\n", t, b));
                t
            }
            Expr::Ident(name) => {
                let t = self.new_temp();
                self.out.push_str(&format!("  LOAD {}, {}\n", t, name));
                t
            }
            Expr::Binary { left, op, right } => {
                let l = self.gen_expr(left);
                let r = self.gen_expr(right);
                let t = self.new_temp();
                let op_name = match op {
                    BinOp::Add => "ADD",
                    BinOp::Sub => "SUB",
                    BinOp::Mul => "MUL",
                    BinOp::Div => "DIV",
                    BinOp::Eq => "EQ",
                    BinOp::NotEq => "NEQ",
                    BinOp::Lt => "LT",
                    BinOp::Gt => "GT",
                    BinOp::LtEq => "LTE",
                    BinOp::GtEq => "GTE",
                };
                self.out.push_str(&format!("  {} {}, {}, {}\n", op_name, t, l, r));
                t
            }
            Expr::Call { callee, args } => {
                let mut arg_regs = Vec::new();
                for arg in args {
                    arg_regs.push(self.gen_expr(arg));
                }
                let t = self.new_temp();
                self.out.push_str(&format!("  CALL {}, {}({})\n", t, callee, arg_regs.join(", ")));
                t
            }
        }
    }
}

use crate::ast::*;
use crate::lexer::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn current(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn advance(&mut self) -> Token {
        let tok = self.current().clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn expect(&mut self, expected: TokenKind) -> Result<Token, String> {
        let tok = self.current().clone();
        if tok.kind == expected {
            self.advance();
            Ok(tok)
        } else {
            Err(format!("[{}:{}] Ожидался {:?}, но получен {:?}", tok.line, tok.col, expected, tok.kind))
        }
    }

    fn parse_ident(&mut self) -> Result<String, String> {
        let tok = self.current().clone();
        if let TokenKind::Ident(name) = tok.kind {
            self.advance();
            Ok(name)
        } else {
            Err(format!("[{}:{}] Ожидался идентификатор, но получен {:?}", tok.line, tok.col, tok.kind))
        }
    }

    fn parse_type(&mut self) -> Result<Type, String> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::TypeInt => Ok(Type::Int),
            TokenKind::TypeFloat => Ok(Type::Float),
            TokenKind::TypeStr => Ok(Type::Str),
            TokenKind::TypeBool => Ok(Type::Bool),
            TokenKind::Ident(name) => Ok(Type::Custom(name)),
            _ => Err(format!("[{}:{}] Ожидался тип данных, но получен {:?}", tok.line, tok.col, tok.kind)),
        }
    }

    pub fn parse_program(&mut self) -> Result<Program, String> {
        let mut structs = Vec::new();
        let mut functions = Vec::new();
        while self.current().kind != TokenKind::Eof {
            match self.current().kind {
                TokenKind::Struct => structs.push(self.parse_struct()?),
                TokenKind::Fn => functions.push(self.parse_function()?),
                _ => {
                    let tok = self.current();
                    return Err(format!("[{}:{}] Ожидалось fn или struct, получено {:?}", tok.line, tok.col, tok.kind));
                }
            }
        }
        Ok(Program { structs, functions })
    }

    fn parse_struct(&mut self) -> Result<StructDef, String> {
        self.expect(TokenKind::Struct)?;
        let name = self.parse_ident()?;
        self.expect(TokenKind::LBrace)?;
        let mut fields = Vec::new();
        while self.current().kind != TokenKind::RBrace && self.current().kind != TokenKind::Eof {
            let fname = self.parse_ident()?;
            self.expect(TokenKind::Colon)?;
            let fty = self.parse_type()?;
            fields.push(StructField { name: fname, ty: fty });
            if self.current().kind == TokenKind::Comma { self.advance(); } else { break; }
        }
        self.expect(TokenKind::RBrace)?;
        Ok(StructDef { name, fields })
    }

    fn parse_function(&mut self) -> Result<Function, String> {
        self.expect(TokenKind::Fn)?;
        let name = self.parse_ident()?;
        self.expect(TokenKind::LParen)?;
        let mut params = Vec::new();
        while self.current().kind != TokenKind::RParen && self.current().kind != TokenKind::Eof {
            let pname = self.parse_ident()?;
            self.expect(TokenKind::Colon)?;
            let pty = self.parse_type()?;
            params.push(Param { name: pname, ty: pty });
            if self.current().kind == TokenKind::Comma { self.advance(); } else { break; }
        }
        self.expect(TokenKind::RParen)?;
        self.expect(TokenKind::Arrow)?;
        let ret_type = self.parse_type()?;
        let body = self.parse_block()?;
        Ok(Function { name, params, ret_type, body })
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect(TokenKind::LBrace)?;
        let mut stmts = Vec::new();
        while self.current().kind != TokenKind::RBrace && self.current().kind != TokenKind::Eof {
            stmts.push(self.parse_stmt()?);
        }
        self.expect(TokenKind::RBrace)?;
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, String> {
        match self.current().kind {
            TokenKind::Let => {
                self.advance();
                let name = self.parse_ident()?;
                self.expect(TokenKind::Colon)?;
                let ty = self.parse_type()?;
                self.expect(TokenKind::Assign)?;
                let value = self.parse_expr()?;
                self.expect(TokenKind::Semicolon)?;
                Ok(Stmt::Let { name, ty, value })
            }
            TokenKind::If => {
                self.advance();
                let cond = self.parse_expr()?;
                let then_branch = self.parse_block()?;
                let else_branch = if self.current().kind == TokenKind::Else {
                    self.advance();
                    Some(self.parse_block()?)
                } else { None };
                Ok(Stmt::If { cond, then_branch, else_branch })
            }
            TokenKind::While => {
                self.advance();
                let cond = self.parse_expr()?;
                let body = self.parse_block()?;
                Ok(Stmt::While { cond, body })
            }
            TokenKind::Return => {
                self.advance();
                if self.current().kind == TokenKind::Semicolon {
                    self.advance();
                    Ok(Stmt::Return(None))
                } else {
                    let expr = self.parse_expr()?;
                    self.expect(TokenKind::Semicolon)?;
                    Ok(Stmt::Return(Some(expr)))
                }
            }
            TokenKind::Ident(_) => {
                if self.tokens.get(self.pos + 1).map(|t| &t.kind) == Some(&TokenKind::Assign) {
                    let name = self.parse_ident()?;
                    self.expect(TokenKind::Assign)?;
                    let value = self.parse_expr()?;
                    self.expect(TokenKind::Semicolon)?;
                    Ok(Stmt::Assign { name, value })
                } else {
                    let expr = self.parse_expr()?;
                    self.expect(TokenKind::Semicolon)?;
                    Ok(Stmt::ExprStmt(expr))
                }
            }
            _ => {
                let expr = self.parse_expr()?;
                self.expect(TokenKind::Semicolon)?;
                Ok(Stmt::ExprStmt(expr))
            }
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, String> { self.parse_comparison() }

    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_term()?;
        loop {
            let op = match self.current().kind {
                TokenKind::Eq => BinOp::Eq,
                TokenKind::NotEq => BinOp::NotEq,
                TokenKind::Lt => BinOp::Lt,
                TokenKind::Gt => BinOp::Gt,
                TokenKind::LtEq => BinOp::LtEq,
                TokenKind::GtEq => BinOp::GtEq,
                _ => break,
            };
            self.advance();
            let right = self.parse_term()?;
            left = Expr::Binary { left: Box::new(left), op, right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_factor()?;
        loop {
            let op = match self.current().kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_factor()?;
            left = Expr::Binary { left: Box::new(left), op, right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_primary()?;
        loop {
            let op = match self.current().kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                _ => break,
            };
            self.advance();
            let right = self.parse_primary()?;
            left = Expr::Binary { left: Box::new(left), op, right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::IntLit(v) => Ok(Expr::IntLit(v)),
            TokenKind::FloatLit(v) => Ok(Expr::FloatLit(v)),
            TokenKind::StrLit(s) => Ok(Expr::StrLit(s)),
            TokenKind::True => Ok(Expr::BoolLit(true)),
            TokenKind::False => Ok(Expr::BoolLit(false)),
            TokenKind::Ident(name) => {
                if self.current().kind == TokenKind::LParen {
                    self.advance();
                    let mut args = Vec::new();
                    while self.current().kind != TokenKind::RParen && self.current().kind != TokenKind::Eof {
                        args.push(self.parse_expr()?);
                        if self.current().kind == TokenKind::Comma { self.advance(); } else { break; }
                    }
                    self.expect(TokenKind::RParen)?;
                    Ok(Expr::Call { callee: name, args })
                } else {
                    Ok(Expr::Ident(name))
                }
            }
            TokenKind::LParen => {
                let expr = self.parse_expr()?;
                self.expect(TokenKind::RParen)?;
                Ok(expr)
            }
            _ => Err(format!("[{}:{}] Неожиданный токен в выражении: {:?}", tok.line, tok.col, tok.kind)),
        }
    }
}

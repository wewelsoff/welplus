mod ast;
mod codegen;
mod lexer;
mod parser;
mod typechecker;

use std::env;
use std::fs;
use std::path::Path;
use std::process;

use codegen::IrGenerator;
use lexer::Lexer;
use parser::Parser;
use typechecker::TypeChecker;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Использование: cargo run -- <путь_к_файлу.wel>");
        process::exit(1);
    }

    let file_path = &args[1];
    let source = fs::read_to_string(file_path).unwrap_or_else(|err| {
        eprintln!("Не удалось прочитать файл '{}': {}", file_path, err);
        process::exit(1);
    });

    let mut lexer = Lexer::new(&source);
    let tokens = lexer.tokenize().unwrap_or_else(|e| {
        eprintln!("Ошибка лексера: {}", e);
        process::exit(1);
    });

    let mut parser = Parser::new(tokens);
    let program = parser.parse_program().unwrap_or_else(|e| {
        eprintln!("Ошибка парсера: {}", e);
        process::exit(1);
    });

    let mut checker = TypeChecker::new();
    checker.check_program(&program).unwrap_or_else(|e| {
        eprintln!("Ошибка типизации (TypeChecker): {}", e);
        process::exit(1);
    });

    let mut ir_gen = IrGenerator::new();
    let ir_code = ir_gen.generate(&program);

    let out_path = Path::new(file_path).with_extension("welir");
    fs::write(&out_path, &ir_code).unwrap_or_else(|e| {
        eprintln!("Ошибка записи IR-файла: {}", e);
        process::exit(1);
    });

    println!(
        "=== TypeCheck OK | Скомпилировано в {} ===\n{}",
        out_path.display(),
        ir_code
    );
}

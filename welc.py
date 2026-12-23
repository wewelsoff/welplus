import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
RUST_BIN = ROOT / "compiler-rust" / "target" / "debug" / "compiler-rust.exe"
CPP_BIN = ROOT / "runtime-cpp" / "welvm.exe"
JAVA_DIR = ROOT / "inspector-java" / "src"
JAVA_BIN = r"C:\Program Files\JetBrains\IntelliJ IDEA Community Edition 2024.3.2.2\jbr\bin\java.exe"


def run_step(title: str, cmd: list, cwd: Path = ROOT):
    print(f"\n>>> [{title}]")
    res = subprocess.run(cmd, cwd=str(cwd))
    if res.returncode != 0:
        print(f"[ОШИБКА] Этап '{title}' завершился с кодом {res.returncode}")
        sys.exit(res.returncode)


def main():
    if len(sys.argv) < 2:
        print("Использование: python welc.py <путь_к_файлу.wel> [--no-inspect]")
        sys.exit(1)

    wel_file = Path(sys.argv[1]).resolve()
    if not wel_file.exists():
        print(f"Файл не найден: {wel_file}")
        sys.exit(1)

    ir_file = wel_file.with_suffix(".welir")
    skip_inspect = "--no-inspect" in sys.argv

    # 1. Компиляция .wel -> .welir на Rust
    if RUST_BIN.exists():
        run_step("1/3 Rust Frontend (Wel+ -> WelIR)", [str(RUST_BIN), str(wel_file)])
    else:
        run_step(
            "1/3 Rust Frontend (cargo run)",
            ["cargo", "run", "--quiet", "--", str(wel_file)],
            cwd=ROOT / "compiler-rust",
        )

    # 2. Статический анализ и CFG на Java
    if not skip_inspect:
        java_exe = JAVA_BIN if Path(JAVA_BIN).exists() else "java"
        run_step(
            "2/3 Java IR Inspector & CFG Analyzer",
            [java_exe, "-Dfile.encoding=UTF-8", "Main", str(ir_file)],
            cwd=JAVA_DIR,
        )

    # 3. Выполнение на нативной C++ VM
    run_step("3/3 C++ Native Runtime (WelVM)", [str(CPP_BIN), str(ir_file)])


if __name__ == "__main__":
    main()

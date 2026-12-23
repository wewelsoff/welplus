# 🚀 Wel+ Programming Language

![Language](https://shields.io)
![Frontend](https://shields.io)
![Verifier](https://shields.io)
![Runtime](https://shields.io)
![Platform](https://shields.io)

**Wel+** (*pronounced "Well-Plus"*, formerly *Diney*) is an experimental, statically typed compiled programming language featuring a custom three-address register intermediate representation (**WelIR**) and deterministic hardware thread-to-core affinity (`run_on_core`).

The project is built on a **polyglot architecture**, where each stage of the compilation and execution pipeline is engineered in the language best suited for its domain:

1. **🦀 Compiler Frontend (`compiler-rust` — Rust):**
   * Custom UTF-8 Lexer (`lexer.rs`) with precise line/column span tracking.
   * Hand-written Recursive Descent Parser (`parser.rs`, `ast.rs`).
   * Strict Static Semantic Analyzer & Type Checker (`typechecker.rs`).
   * Three-Address Register Code Generator (`codegen.rs`) emitting `.welir`.
2. **☕ Static Verifier & CFG Analyzer (`inspector-java` — Java):**
   * Validates jump targets (`JMP`, `JMP_IF_FALSE`) and virtual register liveness (`%t0`, `%t1`...).
   * Partitions instructions into **Basic Blocks** to build a **Control Flow Graph (CFG)**.
3. **⚙️ Native Virtual Machine (`runtime-cpp` — C++17 / Win32 API):**
   * High-performance register-based **WelVM** (`main.cpp`).
   * Direct OS thread creation and hardware core pinning via Win32 `SetThreadAffinityMask`.
4. **🐍 Unified CLI Driver (`welc.py` — Python):**
   * Orchestrates the entire `Rust → Java → C++` pipeline in a single command.

---

## 📚 Official Documentation (GitHub Wiki)

Full technical documentation, language specs, and internals are available in the **[Wel+ Wiki](https://github.com)**:

* 🏠 **[Home & Language Infobox](https://github.com)** — Overview, paradigms, and toolchain summary.
* 🏗️ **[Pipeline & WelVM Architecture](https://github.com)** — Deep dive into the Rust frontend, Java CFG verifier, and C++17 VM.
* 📝 **[Syntax & Type System Reference](https://github.com)** — Primitive types (`int`, `float`, `str`, `bool`), functions, control flow, and `struct` definitions.
* 🔧 **[WelIR Specification](https://github.com)** — Intermediate representation format and complete opcode catalog.
* 🧵 **[Multithreading & Core Affinity Guide](https://github.com)** — How `cpu_cores()`, `clock_ms()`, and `run_on_core()` work on Windows x86-64.

---

## 💻 Code Example (`examples/benchmark.wel`)

```rust
fn worker_task() -> int {
    let start: int = clock_ms();
    let i: int = 0;
    let sum: int = 0;

    while i < 500000 {
        sum = sum + (i * 3) % 7;
        i = i + 1;
    }

    let elapsed: int = clock_ms() - start;
    print("Core task finished! Checksum:");
    print(sum);
    print("Elapsed time (ms):");
    print(elapsed);
    return 0;
}

fn main() -> int {
    let cores: int = cpu_cores();
    print("Detected logical CPU cores:");
    print(cores);

    // Pin worker_task strictly to logical core #1
    run_on_core(1, "worker_task");
    return 0;
}
```

---

## ⚡ Quick Start

### Prerequisites
* **Rust** (`cargo` / `rustc`)
* **Java JDK** (`javac` / `java`)
* **C++17 Compiler** (`clang++` or `g++` with Win32 headers)
* **Python 3.10+**

### Build & Run
1. Build the C++ runtime VM:
   ```bash
   g++ -O3 -std=c++17 runtime-cpp/src/main.cpp -o runtime-cpp/welvm.exe
   ```
2. Run any `.wel` program through the unified pipeline:
   ```bash
   python welc.py examples/hello.wel
   python welc.py examples/benchmark.wel
   ```

---

## 📂 Repository Structure

```text
welplus/
├── compiler-rust/     # Rust lexer, recursive descent parser, typechecker & WelIR codegen
├── inspector-java/    # Java static IR validator & Control Flow Graph (CFG) analyzer
├── runtime-cpp/       # C++17 register-based WelVM & Win32 thread affinity runtime
├── examples/          # Sample programs (hello.wel, benchmark.wel)
├── spec/              # Language specification notes
├── welc.py            # Unified Python CLI compiler & runner
└── README.md
```

---

## 👤 Author

Created by **Danya ([wewelsoff](https://github.com))** • Personal Website: **[wewelsoff.github.io](https://github.io)**

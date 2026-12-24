<div align="center">
  <img src="logo.svg" width="120" height="120" alt="Wel+ Logo">
  <h1>Wel+ Programming Language</h1>
  <p><strong>Statically typed compiled language with deterministic thread-to-core affinity and a polyglot toolchain.</strong></p>

  <p>
    <a href="https://github.com">
      <img src="https://shields.io" alt="Latest Release">
    </a>
    <img src="https://shields.io" alt="Rust">
    <img src="https://shields.io" alt="Java">
    <img src="https://shields.io" alt="C++17">
    <img src="https://shields.io" alt="Windows x86-64">
  </p>

  <p>
    <a href="https://github.com">Download v1.0.0</a> •
    <a href="https://github.com">Documentation (Wiki)</a> •
    <a href="https://github.com">Language Syntax</a> •
    <a href="https://github.com">WelIR Spec</a>
  </p>
</div>

---

## Overview

**Wel+** (pronounced *"Well-Plus"*, formerly *Diney*) is an experimental, statically typed programming language engineered around predictable multithreaded execution and explicit CPU core scheduling on Windows x86-64.

Instead of a monolithic codebase, the toolchain follows a **modular polyglot pipeline** where each phase is implemented in a dedicated language and connected via a custom three-address register intermediate representation (**WelIR**):

| Stage | Component | Language | Responsibilities |
| :--- | :--- | :--- | :--- |
| **1. Frontend** | `compiler-rust` | **Rust** | UTF-8 lexical analysis, recursive descent AST parsing, static type checking, and `.welir` code generation. |
| **2. Verification** | `inspector-java` | **Java** | Static validation of jump labels, virtual register liveness (`%t0`, `%t1`...), and Control Flow Graph (CFG) basic block analysis. |
| **3. Execution** | `runtime-cpp` | **C++17** | Register-based virtual machine (**WelVM**) with isolated call frames and Win32 API hardware thread affinity. |
| **4. Orchestration** | `welc.py` / `wel.bat` | **Python / Batch** | Unified CLI drivers automating compilation, verification, and execution in a single step. |

---

## Getting Started

### Option 1: Prebuilt Release (Recommended)
You do not need Rust or C++ compilers installed to run `.wel` programs:

1. Download **`WelPlus-v1.0-win64.zip`** from the [Releases](https://github.com) page and extract it.
2. Ensure **Java Runtime (JRE 11+)** is available in your `PATH` (or pass `--no-inspect` to bypass static IR verification).
3. Run an example from Command Prompt or PowerShell:
   ```bat
   wel.bat examples\hello.wel
   wel.bat examples\benchmark.wel
   ```

### Option 2: Building from Source
Requires **Rust** (`cargo`), **Java JDK** (`javac`), **C++17** (`g++` or `clang++`), and **Python 3.10+**.

```bash
# 1. Build the C++17 runtime VM
g++ -O3 -std=c++17 runtime-cpp/src/main.cpp -o runtime-cpp/welvm.exe

# 2. Compile, verify, and execute a program
python welc.py examples/hello.wel
```

---

## Language Example

Wel+ supports static primitive types (`int`, `float`, `str`, `bool`), user-defined `struct` types, structured control flow (`if / else`, `while`), and built-in concurrency intrinsics (`cpu_cores`, `clock_ms`, `run_on_core`):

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
    print("Worker finished. Checksum:");
    print(sum);
    print("Elapsed time (ms):");
    print(elapsed);
    return 0;
}

fn main() -> int {
    let cores: int = cpu_cores();
    print("Logical CPU cores detected:");
    print(cores);

    // Spawn a dedicated OS thread pinned strictly to logical core #1
    run_on_core(1, "worker_task");
    return 0;
}
```

---

## Documentation

Comprehensive technical guides are maintained in the [GitHub Wiki](https://github.com):

* **[Architecture & WelVM Internals](https://github.com)** — Pipeline flow, `CallFrame` register model, and design rationale.
* **[Language Syntax & Type System](https://github.com)** — Grammar, variable scoping, structs, and type rules.
* **[WelIR Specification](https://github.com)** — Textual IR format, opcode reference, and CFG validation rules.
* **[Multithreading & Thread Affinity](https://github.com)** — Mechanics of `SetThreadAffinityMask` and deterministic core pinning.

---

## Repository Layout

```text
welplus/
├── compiler-rust/     # Rust lexer, AST parser, typechecker, and WelIR code generator
├── inspector-java/    # Java static IR validator and Control Flow Graph analyzer
├── runtime-cpp/       # C++17 register virtual machine (WelVM) and Win32 bindings
├── examples/          # Reference programs (hello.wel, benchmark.wel)
├── spec/              # Language specification notes
├── logo.svg           # Official Wel+ vector emblem
├── welc.py            # Python CLI toolchain orchestrator
├── build_release.bat  # Automated Windows x86-64 release packaging script
└── README.md
```

---

## Author

Developed by **Danya ([wewelsoff](https://github.com))** — [wewelsoff.github.io](https://github.io)


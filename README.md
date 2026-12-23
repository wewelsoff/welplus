# Wel+ Programming Language

**Wel+** (`.wel`) — экспериментальный компилируемый язык программирования со строгой статической типизацией, собственным трехадресным промежуточным представлением (**WelIR**) и поддержкой аппаратной привязки потоков к ядрам процессора (`run_on_core`).

Проект построен на **полиглотной архитектуре**, где каждый компонент написан на оптимальном для своей задачи языке:

1. **Frontend Compiler (`compiler-rust` — Rust):**
   * Лексер (`lexer.rs`) с точным трекингом строк и столбцов.
   * Рекурсивный нисходящий парсер AST (`parser.rs`, `ast.rs`).
   * Строгий семантический анализатор и проверка типов (`typechecker.rs`).
   * Генератор трехадресного промежуточного кода `WelIR` (`codegen.rs`).
2. **IR Inspector & CFG Analyzer (`inspector-java` — Java):**
   * Статический валидатор байткода/IR (проверка целостности меток и переходов).
   * Построение и визуализация графа потока управления (**Control Flow Graph — Basic Blocks**).
   * Анализ использования виртуальных регистров и локальных переменных.
3. **Native Virtual Machine & System Runtime (`runtime-cpp` — C++17 / Win32 API):**
   * Быстрая регистровая виртуальная машина **WelVM** для исполнения `.welir`.
   * Прямая интеграция с системными вызовами ОС Windows (`GetSystemInfo`, `SetThreadAffinityMask`, `std::chrono`).
4. **Unified CLI Driver (`welc.py` — Python):**
   * Единый конвейер сборки, статической верификации и запуска программ `.wel` одной командой.

---

## Архитектура конвейера

```text
  [ source.wel ]
        │
        ▼  (1) Rust Frontend: Lexer -> Parser -> TypeChecker -> CodeGen
  [ source.welir ]
        │
        ├──► (2) Java Inspector: CFG Validation & Basic Block Graph
        │
        ▼  (3) C++17 WelVM: Native Execution & Win32 CPU Core Pinning
  [ Program Output ]
```

---

## Пример кода на Wel+ (`examples/benchmark.wel`)

```wel
fn worker_loop() -> int {
    let i: int = 0;
    let acc: int = 0;

    while i < 500000 {
        acc = acc + i;
        i = i + 1;
    }

    print("Worker finished on pinned CPU core! Sum:");
    print(acc);
    return acc;
}

fn main() -> int {
    let cores: int = cpu_cores();
    print("Logical CPU cores detected:");
    print(cores);

    let t0: int = clock_ms();
    run_on_core(1, "worker_loop");

    let elapsed: int = clock_ms() - t0;
    print("Total execution time (ms):");
    print(elapsed);
    return 0;
}
```

---

## Сборка и запуск

### Требования
* **Rust** (`cargo`)
* **C++17** (`g++` / `clang++` с поддержкой Windows API)
* **Java JDK 17+** (`javac` / `java`)
* **Python 3.10+**

### 1. Сборка компонентов
```powershell
# Сборка компилятора на Rust
cd compiler-rust
cargo build
cd ..

# Сборка виртуальной машины на C++
g++ -O3 -std=c++17 runtime-cpp\src\main.cpp -o runtime-cpp\welvm.exe

# Компиляция статического анализатора на Java
javac -encoding UTF-8 inspector-java\src\Main.java
```

### 2. Запуск программы на Wel+
```powershell
python welc.py examples\benchmark.wel
```

---

## Автор
Разработано **Даней (`wewelsoff`)** — [GitHub Profile](https://github.com)


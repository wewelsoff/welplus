import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.*;

public class Main {

    static class FunctionStats {
        String name;
        String signature;
        List<String> instructions = new ArrayList<>();
        Set<String> definedLabels = new LinkedHashSet<>();
        List<String> referencedLabels = new ArrayList<>();
        Set<String> registers = new LinkedHashSet<>();
        Set<String> variables = new LinkedHashSet<>();
        int branchCount = 0;
        int callCount = 0;
    }

    public static void main(String[] args) {
        if (args.length < 1) {
            System.err.println("Использование: java Main <путь_к_файлу.welir>");
            System.exit(1);
        }

        Path irPath = Path.of(args[0]);
        List<String> lines;
        try {
            lines = Files.readAllLines(irPath);
        } catch (IOException e) {
            System.err.println("Не удалось прочитать файл: " + irPath);
            System.exit(1);
            return;
        }

        List<FunctionStats> functions = new ArrayList<>();
        List<String> structs = new ArrayList<>();
        FunctionStats current = null;

        for (String rawLine : lines) {
            String line = rawLine.trim();
            if (line.isEmpty()) continue;

            if (line.startsWith("STRUCT ")) {
                structs.add(line);
            } else if (line.startsWith("FUNC ")) {
                current = new FunctionStats();
                current.signature = line;
                int lp = line.indexOf('(');
                current.name = line.substring(5, lp).trim();
                functions.add(current);
            } else if (line.equals("END_FUNC")) {
                current = null;
            } else if (current != null) {
                current.instructions.add(line);

                if (line.startsWith("LABEL ")) {
                    current.definedLabels.add(line.substring(6).trim());
                } else if (line.startsWith("JMP_IF_FALSE ")) {
                    current.branchCount++;
                    String[] parts = line.substring(13).split(",");
                    if (parts.length == 2) {
                        current.referencedLabels.add(parts[1].trim());
                    }
                } else if (line.startsWith("JMP ")) {
                    current.branchCount++;
                    current.referencedLabels.add(line.substring(4).trim());
                } else if (line.startsWith("CALL ")) {
                    current.callCount++;
                } else if (line.startsWith("STORE ") || line.startsWith("LOAD ")) {
                    String[] parts = line.split("\\s+|,");
                    for (String p : parts) {
                        if (!p.isEmpty() && !p.equals("STORE") && !p.equals("LOAD") && !p.startsWith("%t")) {
                            current.variables.add(p);
                        }
                    }
                }

                for (String token : line.split("[\\s,()]+")) {
                    if (token.startsWith("%t")) {
                        current.registers.add(token);
                    }
                }
            }
        }

        printReport(irPath.toString(), structs, functions);
    }

    private static void printReport(String fileName, List<String> structs, List<FunctionStats> functions) {
        System.out.println("==================================================");
        System.out.println("  Wel+ IR Inspector & Static Analyzer (Java)");
        System.out.println("  Файл: " + fileName);
        System.out.println("==================================================");

        if (!structs.isEmpty()) {
            System.out.println("\n[Структуры данных]: " + structs.size());
            for (String s : structs) {
                System.out.println("  • " + s);
            }
        }

        int totalErrors = 0;

        for (FunctionStats fn : functions) {
            System.out.println("\n--------------------------------------------------");
            System.out.println("Функция: " + fn.signature);
            System.out.println("  • Инструкций IR : " + fn.instructions.size());
            System.out.println("  • Вирт. регистры: " + fn.registers.size() + " " + fn.registers);
            System.out.println("  • Переменные    : " + fn.variables);
            System.out.println("  • Ветвления     : " + fn.branchCount);
            System.out.println("  • Вызовы CALL   : " + fn.callCount);

            // Проверка валидности меток перехода
            List<String> missingLabels = new ArrayList<>();
            for (String ref : fn.referencedLabels) {
                if (!fn.definedLabels.contains(ref)) {
                    missingLabels.add(ref);
                }
            }

            if (missingLabels.isEmpty()) {
                System.out.println("  • Валидация CFG : [OK] Все метки переходов корректны");
            } else {
                System.out.println("  • Валидация CFG : [ERROR] Несуществующие метки: " + missingLabels);
                totalErrors += missingLabels.size();
            }

            // Визуализация графа базовых блоков
            System.out.println("  • Граф потока выполнения (Basic Blocks):");
            System.out.println("      [ENTRY] -> Block_0");
            int blockIdx = 1;
            for (String ins : fn.instructions) {
                if (ins.startsWith("LABEL ")) {
                    System.out.println("      ├──> " + ins + " (Block_" + blockIdx++ + ")");
                } else if (ins.startsWith("JMP") || ins.startsWith("RET")) {
                    System.out.println("      │      └─ " + ins);
                }
            }
        }

        System.out.println("\n==================================================");
        System.out.println("Итог проверки: " + (totalErrors == 0 ? "УСПЕШНО (0 ошибок)" : "ОШИБОК: " + totalErrors));
        System.out.println("==================================================");
    }
}

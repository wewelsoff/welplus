#include <iostream>
#include <fstream>
#include <sstream>
#include <vector>
#include <string>
#include <unordered_map>
#include <variant>
#include <thread>
#include <chrono>
#include <windows.h>

using Value = std::variant<int64_t, double, std::string, bool>;

struct Instr {
    std::string op;
    std::vector<std::string> args;
};

struct FunctionIR {
    std::string name;
    std::vector<std::string> params;
    std::vector<Instr> code;
    std::unordered_map<std::string, size_t> labels;
};

static std::string trim(const std::string& s) {
    size_t a = s.find_first_not_of(" \t\r\n");
    if (a == std::string::npos) return "";
    size_t b = s.find_last_not_of(" \t\r\n");
    return s.substr(a, b - a + 1);
}

static std::vector<std::string> split_args(const std::string& s) {
    std::vector<std::string> res;
    std::string cur;
    bool in_str = false;
    int depth = 0;
    for (char c : s) {
        if (c == '"') {
            in_str = !in_str;
            cur += c;
        } else if (!in_str && c == '(') {
            depth++;
            cur += c;
        } else if (!in_str && c == ')') {
            depth--;
            cur += c;
        } else if (c == ',' && !in_str && depth == 0) {
            res.push_back(trim(cur));
            cur.clear();
        } else {
            cur += c;
        }
    }
    if (!trim(cur).empty()) res.push_back(trim(cur));
    return res;
}

class WelVM {
public:
    std::unordered_map<std::string, FunctionIR> functions;

    bool load_ir(const std::string& path) {
        std::ifstream file(path);
        if (!file.is_open()) return false;
        std::string line;
        FunctionIR* cur_fn = nullptr;

        while (std::getline(file, line)) {
            line = trim(line);
            if (line.empty()) continue;

            if (line.rfind("FUNC ", 0) == 0) {
                FunctionIR fn;
                size_t lp = line.find('(');
                size_t rp = line.find(')');
                fn.name = trim(line.substr(5, lp - 5));
                std::string p_str = trim(line.substr(lp + 1, rp - lp - 1));
                if (!p_str.empty()) {
                    for (auto& p : split_args(p_str)) {
                        size_t col = p.find(':');
                        fn.params.push_back(trim(p.substr(0, col)));
                    }
                }
                functions[fn.name] = fn;
                cur_fn = &functions[fn.name];
            } else if (line == "END_FUNC") {
                cur_fn = nullptr;
            } else if (cur_fn) {
                if (line.rfind("LABEL ", 0) == 0) {
                    std::string lbl = trim(line.substr(6));
                    cur_fn->labels[lbl] = cur_fn->code.size();
                } else {
                    size_t sp = line.find(' ');
                    Instr ins;
                    if (sp == std::string::npos) {
                        ins.op = line;
                    } else {
                        ins.op = line.substr(0, sp);
                        ins.args = split_args(line.substr(sp + 1));
                    }
                    cur_fn->code.push_back(ins);
                }
            }
        }
        return true;
    }

    Value call_function(const std::string& fn_name, const std::vector<Value>& call_args) {
        if (fn_name == "print") {
            for (size_t i = 0; i < call_args.size(); ++i) {
                print_val(call_args[i]);
                if (i + 1 < call_args.size()) std::cout << " ";
            }
            std::cout << "\n";
            return int64_t(0);
        }
        if (fn_name == "cpu_cores") {
            SYSTEM_INFO sysinfo;
            GetSystemInfo(&sysinfo);
            return static_cast<int64_t>(sysinfo.dwNumberOfProcessors);
        }
        if (fn_name == "clock_ms") {
            using namespace std::chrono;
            auto now = steady_clock::now().time_since_epoch();
            return static_cast<int64_t>(duration_cast<milliseconds>(now).count());
        }
        if (fn_name == "run_on_core" && call_args.size() >= 2) {
            int64_t core_id = std::get<int64_t>(call_args[0]);
            std::string target_fn = std::get<std::string>(call_args[1]);
            std::thread worker([this, core_id, target_fn]() {
                SetThreadAffinityMask(GetCurrentThread(), (1ULL << core_id));
                this->call_function(target_fn, {});
            });
            worker.join();
            return int64_t(1);
        }

        auto it = functions.find(fn_name);
        if (it == functions.end()) {
            std::cerr << "[WelVM Error] Неизвестная функция: " << fn_name << "\n";
            return int64_t(0);
        }

        const FunctionIR& fn = it->second;
        std::unordered_map<std::string, Value> vars;
        std::unordered_map<std::string, Value> regs;

        for (size_t i = 0; i < fn.params.size() && i < call_args.size(); ++i) {
            vars[fn.params[i]] = call_args[i];
        }

        size_t ip = 0;
        while (ip < fn.code.size()) {
            const Instr& ins = fn.code[ip];
            if (ins.op == "CONST_INT") {
                regs[ins.args[0]] = std::stoll(ins.args[1]);
            } else if (ins.op == "CONST_FLOAT") {
                regs[ins.args[0]] = std::stod(ins.args[1]);
            } else if (ins.op == "CONST_STR") {
                std::string s = ins.args[1];
                if (s.size() >= 2 && s.front() == '"' && s.back() == '"') s = s.substr(1, s.size() - 2);
                regs[ins.args[0]] = s;
            } else if (ins.op == "CONST_BOOL") {
                regs[ins.args[0]] = (ins.args[1] == "true");
            } else if (ins.op == "STORE") {
                vars[ins.args[0]] = regs[ins.args[1]];
            } else if (ins.op == "LOAD") {
                regs[ins.args[0]] = vars[ins.args[1]];
            } else if (ins.op == "ADD" || ins.op == "SUB" || ins.op == "MUL" || ins.op == "DIV" ||
                       ins.op == "LT" || ins.op == "GT" || ins.op == "LTE" || ins.op == "GTE" ||
                       ins.op == "EQ" || ins.op == "NEQ") {
                regs[ins.args[0]] = eval_binop(ins.op, regs[ins.args[1]], regs[ins.args[2]]);
            } else if (ins.op == "JMP") {
                ip = fn.labels.at(ins.args[0]);
                continue;
            } else if (ins.op == "JMP_IF_FALSE") {
                bool cond = std::holds_alternative<bool>(regs[ins.args[0]]) ? std::get<bool>(regs[ins.args[0]]) : false;
                if (!cond) {
                    ip = fn.labels.at(ins.args[1]);
                    continue;
                }
            } else if (ins.op == "CALL") {
                std::string expr = ins.args[1];
                size_t lp = expr.find('(');
                size_t rp = expr.find(')');
                std::string callee = trim(expr.substr(0, lp));
                std::string a_str = trim(expr.substr(lp + 1, rp - lp - 1));
                std::vector<Value> c_args;
                if (!a_str.empty()) {
                    for (auto& r : split_args(a_str)) c_args.push_back(regs[r]);
                }
                regs[ins.args[0]] = call_function(callee, c_args);
            } else if (ins.op == "RET") {
                if (ins.args[0] == "void") return int64_t(0);
                return regs[ins.args[0]];
            }
            ip++;
        }
        return int64_t(0);
    }

private:
    void print_val(const Value& v) {
        if (std::holds_alternative<int64_t>(v)) std::cout << std::get<int64_t>(v);
        else if (std::holds_alternative<double>(v)) std::cout << std::get<double>(v);
        else if (std::holds_alternative<std::string>(v)) std::cout << std::get<std::string>(v);
        else if (std::holds_alternative<bool>(v)) std::cout << (std::get<bool>(v) ? "true" : "false");
    }

    Value eval_binop(const std::string& op, const Value& a, const Value& b) {
        if (std::holds_alternative<int64_t>(a) && std::holds_alternative<int64_t>(b)) {
            int64_t x = std::get<int64_t>(a), y = std::get<int64_t>(b);
            if (op == "ADD") return x + y;
            if (op == "SUB") return x - y;
            if (op == "MUL") return x * y;
            if (op == "DIV") return y != 0 ? x / y : 0;
            if (op == "LT") return x < y;
            if (op == "GT") return x > y;
            if (op == "LTE") return x <= y;
            if (op == "GTE") return x >= y;
            if (op == "EQ") return x == y;
            if (op == "NEQ") return x != y;
        }
        double x = std::holds_alternative<double>(a) ? std::get<double>(a) : static_cast<double>(std::get<int64_t>(a));
        double y = std::holds_alternative<double>(b) ? std::get<double>(b) : static_cast<double>(std::get<int64_t>(b));
        if (op == "ADD") return x + y;
        if (op == "SUB") return x - y;
        if (op == "MUL") return x * y;
        if (op == "DIV") return y != 0.0 ? x / y : 0.0;
        if (op == "LT") return x < y;
        if (op == "GT") return x > y;
        if (op == "LTE") return x <= y;
        if (op == "GTE") return x >= y;
        if (op == "EQ") return x == y;
        if (op == "NEQ") return x != y;
        return int64_t(0);
    }
};

int main(int argc, char* argv[]) {
    SetConsoleOutputCP(CP_UTF8);
    if (argc < 2) {
        std::cerr << "Использование: welvm.exe <путь_к_файлу.welir>\n";
        return 1;
    }
    WelVM vm;
    if (!vm.load_ir(argv[1])) {
        std::cerr << "Не удалось открыть файл: " << argv[1] << "\n";
        return 1;
    }
    Value res = vm.call_function("main", {});
    if (std::holds_alternative<int64_t>(res)) {
        return static_cast<int>(std::get<int64_t>(res));
    }
    return 0;
}

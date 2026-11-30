import { invoke } from "@tauri-apps/api/core";

const LANGUAGES = [
  "NEXA",
  "Python",
  "Rust",
  "JavaScript",
  "TypeScript",
  "Go",
  "Java",
  "C",
  "C++",
] as const;

type Lang = (typeof LANGUAGES)[number];

const SAMPLES: Record<Lang, string> = {
  NEXA: `action fib(n) {
    if n < 2 {
        return n
    }
    return fib(n - 1) + fib(n - 2)
}

action main() {
    let scores = [10, 20, 30]
    print(fib(10))
    print(len(scores))
}

main()
`,
  Python: `def fib(n):
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)


def main():
    scores = [10, 20, 30]
    print(fib(10))
    print(len(scores))


main()
`,
  Rust: `fn fib(n: i64) -> i64 {
    if n < 2 {
        return n;
    }
    fib(n - 1) + fib(n - 2)
}

fn main() {
    let scores = vec![10, 20, 30];
    println!("{}", fib(10));
    println!("{}", scores.len());
}
`,
  JavaScript: `function fib(n) {
  if (n < 2) {
    return n;
  }
  return fib(n - 1) + fib(n - 2);
}

function main() {
  const scores = [10, 20, 30];
  console.log(fib(10));
  console.log(scores.length);
}

main();
`,
  TypeScript: `function fib(n: number): number {
  if (n < 2) {
    return n;
  }
  return fib(n - 1) + fib(n - 2);
}

function main(): void {
  const scores: number[] = [10, 20, 30];
  console.log(fib(10));
  console.log(scores.length);
}

main();
`,
  Go: `package main

import "fmt"

func fib(n int) int {
	if n < 2 {
		return n
	}
	return fib(n-1) + fib(n-2)
}

func main() {
	scores := []int{10, 20, 30}
	fmt.Println(fib(10))
	fmt.Println(len(scores))
}
`,
  Java: `public class Main {
    static int fib(int n) {
        if (n < 2) {
            return n;
        }
        return fib(n - 1) + fib(n - 2);
    }

    public static void main(String[] args) {
        int[] scores = {10, 20, 30};
        System.out.println(fib(10));
        System.out.println(scores.length);
    }
}
`,
  C: `#include <stdio.h>

int fib(int n) {
    if (n < 2) {
        return n;
    }
    return fib(n - 1) + fib(n - 2);
}

int main(void) {
    int scores[] = {10, 20, 30};
    printf("%d\\n", fib(10));
    printf("%zu\\n", sizeof(scores) / sizeof(scores[0]));
    return 0;
}
`,
  "C++": `#include <iostream>
#include <vector>

int fib(int n) {
    if (n < 2) {
        return n;
    }
    return fib(n - 1) + fib(n - 2);
}

int main() {
    std::vector<int> scores = {10, 20, 30};
    std::cout << fib(10) << std::endl;
    std::cout << scores.size() << std::endl;
    return 0;
}
`,
};

const $ = (id: string) => document.getElementById(id) as HTMLElement;
const fromSelect = $("from-lang") as HTMLSelectElement;
const toSelect = $("to-lang") as HTMLSelectElement;
const sourceEl = $("source-code") as HTMLTextAreaElement;
const targetEl = $("target-code") as HTMLTextAreaElement;
const messageEl = $("message");
const translateBtn = $("translate-btn") as HTMLButtonElement;
const ollamaDot = $("ollama-dot");
const ollamaText = $("ollama-text");

function setMessage(text: string, ok = false) {
  messageEl.textContent = text;
  messageEl.classList.toggle("ok", ok);
}

function fillLanguages() {
  for (const lang of LANGUAGES) {
    fromSelect.add(new Option(lang, lang));
    toSelect.add(new Option(lang, lang));
  }
  fromSelect.value = "NEXA";
  toSelect.value = "Python";
}

function syncLabels() {
  ($("from-label") as HTMLElement).textContent = fromSelect.value;
  ($("to-label") as HTMLElement).textContent = toSelect.value;
}

function ollamaUrl(): string {
  return ($("ollama-url") as HTMLInputElement).value.trim().replace(/\/$/, "");
}

function modelName(): string {
  return ($("model") as HTMLInputElement).value.trim();
}

async function checkOllama() {
  try {
    const models = await invoke<string[]>("check_ollama", {
      ollamaUrl: ollamaUrl(),
    });
    ollamaDot.className = "dot ok";
    const model = modelName();
    if (models.includes(model)) {
      ollamaText.textContent = `Ollama 接続中 — ${model} あり (${models.length}モデル)`;
    } else if (models.length > 0) {
      ollamaText.textContent = `Ollama 接続中 — ${model} がありません。あるモデル: ${models.join(", ")}`;
    } else {
      ollamaText.textContent = "Ollama 接続中 — モデルがありません";
    }
  } catch (e) {
    ollamaDot.className = "dot bad";
    ollamaText.textContent =
      "Ollama に接続できません。Ollama を起動してください（ollama serve）";
    setMessage(String(e));
  }
}

async function translate() {
  const code = sourceEl.value.trim();
  if (!code) {
    setMessage("翻訳元のコードを入力してください。");
    return;
  }
  translateBtn.disabled = true;
  setMessage("翻訳中…（ローカルモデルが考えています）");
  targetEl.value = "";
  try {
    const result = await invoke<string>("translate", {
      sourceLang: fromSelect.value,
      targetLang: toSelect.value,
      code,
      ollamaUrl: ollamaUrl(),
      model: modelName(),
    });
    targetEl.value = result;
    setMessage("翻訳が完了しました。", true);
  } catch (e) {
    setMessage(String(e));
  } finally {
    translateBtn.disabled = false;
  }
}

window.addEventListener("DOMContentLoaded", () => {
  fillLanguages();
  syncLabels();
  sourceEl.value = SAMPLES.NEXA;

  fromSelect.addEventListener("change", () => {
    if (fromSelect.value === toSelect.value) {
      toSelect.value = fromSelect.value === "NEXA" ? "Python" : "NEXA";
    }
    syncLabels();
  });
  toSelect.addEventListener("change", () => {
    if (toSelect.value === fromSelect.value) {
      fromSelect.value = toSelect.value === "NEXA" ? "Python" : "NEXA";
    }
    syncLabels();
  });

  ($("swap-btn") as HTMLButtonElement).addEventListener("click", () => {
    const from = fromSelect.value;
    fromSelect.value = toSelect.value;
    toSelect.value = from;
    const src = sourceEl.value;
    sourceEl.value = targetEl.value;
    targetEl.value = src;
    syncLabels();
  });

  ($("sample-btn") as HTMLButtonElement).addEventListener("click", () => {
    sourceEl.value = SAMPLES[fromSelect.value as Lang];
  });

  ($("copy-btn") as HTMLButtonElement).addEventListener("click", async () => {
    if (!targetEl.value) return;
    await navigator.clipboard.writeText(targetEl.value);
    setMessage("コピーしました。", true);
  });

  translateBtn.addEventListener("click", translate);
  ($("ollama-url") as HTMLInputElement).addEventListener("change", checkOllama);
  ($("model") as HTMLInputElement).addEventListener("change", checkOllama);

  checkOllama();
});

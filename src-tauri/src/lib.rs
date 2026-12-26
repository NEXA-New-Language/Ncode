// Ncode: translate between NEXA and other languages using a local LLM (Ollama).
//
// The local model runs on the user's machine (default http://localhost:11434).
// No API key is needed and no code ever leaves the machine.

use serde::{Deserialize, Serialize};

// A compact reference of the NEXA language, embedded in every translation
// prompt so the local model translates NEXA correctly. See
// NEXA-Grammar.doc for the full grammar.
const NEXA_GRAMMAR: &str = r#"NEXA (version 1.1) — a small, statically checked language that compiles to native code.

RULES
- One statement per line. No semicolons. Line comments start with //.
- No type annotations. Types are inferred.
- Types: Int (64-bit), Float (64-bit), String, Bool, Array(T), Struct.
- Bindings: `let name = value` (immutable), `var name = value` (mutable), `const name = value` (immutable).
- Arithmetic: + - * / %. Comparisons: == != < <= > >=. Logic: and or not (&& || ! also work).
- String concatenation with +. String equality == != compares content.
- if / else / else if: `if cond { ... } else if cond { ... } else { ... }` — no parentheses around the condition.
- while: `while cond { ... }`. repeat: `repeat count { ... }` — runs the block count times.
- Actions (functions): `action name(param1, param2) { ... }`. No parameter types, no return type annotation.
- Return: `return expr` hands a value back; bare `return` exits a void action early. A valued action must return on every path.
- Overloading: several actions may share one name, told apart by inferred parameter types.
- Arrays: `[1, 2, 3]`, `a[i]` reads, `a[i] = v` writes, `len(a)` returns the length. Indexing is bounds-checked. Empty literals are rejected.
- Structs: `struct Point { x: Int, y: Int }`, literal `Point { x: 10, y: 20 }`, field access `p.x`, nested `player.pos.x`. Field types: Int, Float, String, Bool, or another struct.
- Import: `import "utils.nexa"` (file, relative) or `import mylib` (package from ilico.toml).
- Builtins: print(value), assert(condition), len(x). print, assert, len are reserved names.
- There is NO: semicolons, type annotations, ++, --, +=, ternary ?:, for loop, break, continue, switch, exceptions. Use `i = i + 1`, not `i++`.

EXAMPLE
action fib(n) {
    if n < 2 {
        return n
    }
    return fib(n - 1) + fib(n - 2)
}

let scores = [10, 20, 30]
print(fib(10))
print(len(scores))
"#;

#[derive(Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
}

#[derive(Deserialize)]
struct ChatMessageOut {
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    message: ChatMessageOut,
}

#[derive(Deserialize)]
struct TagsResponse {
    models: Vec<TagModel>,
}

#[derive(Deserialize)]
struct TagModel {
    name: String,
}

/// Extract the code from a model reply: prefer the first fenced code block,
/// otherwise return the reply trimmed.
fn extract_code(reply: &str) -> String {
    let trimmed = reply.trim();
    if let Some(start) = trimmed.find("```") {
        let after_fence = &trimmed[start + 3..];
        // Skip the language tag on the fence line, if any.
        let code_start = after_fence.find('\n').map(|i| i + 1).unwrap_or(0);
        let code = &after_fence[code_start..];
        if let Some(end) = code.find("```") {
            return code[..end].trim().to_string();
        }
        return code.trim().to_string();
    }
    trimmed.to_string()
}

fn build_prompt(source_lang: &str, target_lang: &str, code: &str) -> String {
    if target_lang == "NEXA" {
        format!(
            "Translate this {source} program to NEXA.\n\n\
             Follow the NEXA reference below exactly. Output ONLY the NEXA code, \
             in one fenced code block, with no explanation.\n\n\
             NEXA REFERENCE:\n{grammar}\n\n\
             {source} PROGRAM:\n```{source}\n{code}\n```",
            source = source_lang,
            grammar = NEXA_GRAMMAR,
            code = code,
        )
    } else if source_lang == "NEXA" {
        format!(
            "Translate this NEXA program to {target}.\n\n\
             The NEXA program follows the reference below. Translate it faithfully, \
             keeping the same behavior. Output ONLY the {target} code, \
             in one fenced code block, with no explanation.\n\n\
             NEXA REFERENCE:\n{grammar}\n\n\
             NEXA PROGRAM:\n```nexa\n{code}\n```",
            target = target_lang,
            grammar = NEXA_GRAMMAR,
            code = code,
        )
    } else {
        format!(
            "Translate this {source} program to {target}. \
             Output ONLY the {target} code, in one fenced code block, with no explanation.\n\n\
             {source} PROGRAM:\n```{source}\n{code}\n```",
            source = source_lang,
            target = target_lang,
            code = code,
        )
    }
}

/// The translation itself, callable from tests. The Tauri command below is
/// a thin wrapper around it.
pub async fn translate_via_ollama(
    source_lang: &str,
    target_lang: &str,
    code: &str,
    ollama_url: &str,
    model: &str,
) -> Result<String, String> {
    let prompt = build_prompt(source_lang, target_lang, code);
    let client = reqwest::Client::new();
    let url = format!("{}/api/chat", ollama_url.trim_end_matches('/'));
    let resp = client
        .post(&url)
        .json(&ChatRequest {
            model: model.to_string(),
            messages: vec![ChatMessage {
                role: "user".to_string(),
                content: prompt,
            }],
            stream: false,
        })
        .send()
        .await
        .map_err(|e| {
            format!(
                "Ollama に接続できませんでした ({url})。Ollama が起動しているか確認してください。\n{e}",
                url = url,
                e = e
            )
        })?;
    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!(
            "Ollama がエラーを返しました ({status})。モデル '{model}' が pull されているか確認してください（ollama pull {model}）。\n{body}",
            status = status,
            model = model,
            body = body,
        ));
    }
    let parsed: ChatResponse = resp
        .json()
        .await
        .map_err(|e| format!("Ollama の応答を読み取れませんでした: {e}"))?;
    let code_out = extract_code(&parsed.message.content);
    if code_out.is_empty() {
        return Err("モデルが空の応答を返しました。もう一度試してください。".to_string());
    }
    Ok(code_out)
}

/// The model list itself, callable from tests. The Tauri command below is
/// a thin wrapper around it.
pub async fn list_ollama_models(ollama_url: &str) -> Result<Vec<String>, String> {
    let client = reqwest::Client::new();
    let url = format!("{}/api/tags", ollama_url.trim_end_matches('/'));
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| {
            format!(
                "Ollama に接続できませんでした ({url})。Ollama を起動してください（ollama serve）。\n{e}",
                url = url,
                e = e
            )
        })?;
    if !resp.status().is_success() {
        return Err(format!(
            "Ollama がエラーを返しました ({})",
            resp.status()
        ));
    }
    let parsed: TagsResponse = resp
        .json()
        .await
        .map_err(|e| format!("Ollama の応答を読み取れませんでした: {e}"))?;
    Ok(parsed.models.into_iter().map(|m| m.name).collect())
}

#[tauri::command]
async fn translate(
    source_lang: String,
    target_lang: String,
    code: String,
    ollama_url: String,
    model: String,
) -> Result<String, String> {
    translate_via_ollama(&source_lang, &target_lang, &code, &ollama_url, &model).await
}

#[tauri::command]
async fn check_ollama(ollama_url: String) -> Result<Vec<String>, String> {
    list_ollama_models(&ollama_url).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![translate, check_ollama])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

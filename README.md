# Ncode

Translate between [NEXA](https://github.com/NEXA-New-Language/nexa) and other languages, using a local AI model. Your code never leaves your machine.

## How it works

Ncode is a [Tauri](https://tauri.app/) desktop app (Rust + TypeScript/Vite). Translation is done by a local large language model served by [Ollama](https://ollama.com/). The app sends the source code plus a compact reference of the NEXA grammar to the model, and shows the translated code.

- **NEXA → Python / Rust / JavaScript / TypeScript / Go / Java / C / C++**
- **Python / Rust / JavaScript / TypeScript / Go / Java / C / C++ → NEXA**
- Also translates between two non-NEXA languages.

## Requirements

- [Ollama](https://ollama.com/download) installed and running (`ollama serve`)
- A code model pulled, e.g.:

  ```bash
  ollama pull qwen2.5-coder:7b
  ```

  The default model is `qwen2.5-coder:7b`. You can change the model and the Ollama URL in the app. Smaller models (e.g. `qwen2.5-coder:1.5b`) are faster and lighter; larger ones translate better.

## Development

```bash
npm install
npm run tauri dev
```

## Build

```bash
npm run tauri build
```

## Notes

- The NEXA grammar reference sent to the model lives in `src-tauri/src/lib.rs` (`NEXA_GRAMMAR`). It follows the [NEXA grammar documentation](https://github.com/NEXA-New-Language/NEXA-Grammar.doc).
- Translation quality depends on the local model. The app extracts the first fenced code block from the model's reply.
- No API key is needed — everything runs locally.

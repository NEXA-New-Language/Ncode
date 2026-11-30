// Integration test for Ncode's Ollama client (translate / check_ollama).
//
// Runs against a tiny mock Ollama server (tests/mock_ollama.py) so no real
// model is needed. If python3 is unavailable, the tests pass vacuously
// (same pattern as the NEXA win64/macos tests without a toolchain).

use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

const CHECK_PORT: u16 = 11435;
const TRANSLATE_PORT: u16 = 11436;
// 11437 is intentionally left with nothing listening, for the "Ollama down" test.
const DOWN_PORT: u16 = 11437;

fn mock_url(port: u16) -> String {
    format!("http://127.0.0.1:{port}")
}

fn mock_script_path() -> String {
    format!(
        "{}/../tests/mock_ollama.py",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn python_available() -> bool {
    Command::new("python3")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn start_mock(port: u16) -> Option<Child> {
    let child = Command::new("python3")
        .arg(mock_script_path())
        .arg(port.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    // Wait until the server accepts connections.
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return Some(child);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = child;
    None
}

fn stop_mock(mut child: Child) {
    let _ = child.kill();
    let _ = child.wait();
}

#[tokio::test]
async fn check_ollama_lists_models() {
    if !python_available() {
        eprintln!("python3 not available; skipping mock Ollama test");
        return;
    }
    let Some(mock) = start_mock(CHECK_PORT) else {
        eprintln!("mock Ollama server did not start; skipping");
        return;
    };
    let models = ncode_lib::list_ollama_models(&mock_url(CHECK_PORT))
        .await
        .expect("check_ollama should succeed against the mock");
    assert!(models.contains(&"qwen2.5-coder:7b".to_string()));
    assert!(models.contains(&"qwen2.5-coder:1.5b".to_string()));
    stop_mock(mock);
}

#[tokio::test]
async fn translate_strips_fence_and_returns_code() {
    if !python_available() {
        eprintln!("python3 not available; skipping mock Ollama test");
        return;
    }
    let Some(mock) = start_mock(TRANSLATE_PORT) else {
        eprintln!("mock Ollama server did not start; skipping");
        return;
    };
    let nexa = "action fib(n) {\n    if n < 2 {\n        return n\n    }\n    return fib(n - 1) + fib(n - 2)\n}\n";
    let out = ncode_lib::translate_via_ollama(
        "NEXA",
        "Python",
        nexa,
        &mock_url(TRANSLATE_PORT),
        "qwen2.5-coder:7b",
    )
    .await
    .expect("translate should succeed against the mock");
    // The mock returns a fenced block; the fence must be stripped.
    assert!(!out.contains("```"), "fence was not stripped: {out}");
    assert!(out.contains("def fib(n):"), "unexpected output: {out}");
    assert!(out.contains("fib(n - 1) + fib(n - 2)"));
    stop_mock(mock);
}

#[tokio::test]
async fn translate_fails_clearly_when_ollama_is_down() {
    // Port 11437 has nothing listening, so this must fail with a clear message.
    let err = ncode_lib::translate_via_ollama(
        "NEXA",
        "Python",
        "print(1)",
        &mock_url(DOWN_PORT),
        "qwen2.5-coder:7b",
    )
    .await
    .expect_err("translate should fail when Ollama is down");
    assert!(
        err.contains("Ollama"),
        "error should name Ollama: {err}"
    );
}

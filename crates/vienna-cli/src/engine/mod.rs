use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{oneshot, Mutex};

use crate::error::{Result, ViennaError};

pub const PROTOCOL_VERSION: u32 = 1;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn next_id() -> String {
    format!("req-{}", NEXT_ID.fetch_add(1, Ordering::SeqCst))
}

/// How the Python engine is located and launched.
#[derive(Debug, Clone)]
pub enum EngineLaunch {
    /// A standalone `vienna-engine` executable (bundled or installed).
    Binary(PathBuf),
    /// `python3 -m vienna_engine` with PYTHONPATH pointing at the package dir.
    Module {
        python: PathBuf,
        package_dir: PathBuf,
    },
    /// `python3 -m vienna_engine` relying on an installed package.
    Installed { python: PathBuf },
}

impl EngineLaunch {
    /// Resolve how to launch the engine, in order of preference.
    pub fn resolve() -> Result<Self> {
        // 1. Explicit override.
        if let Ok(path) = std::env::var("VIENNA_ENGINE_BIN") {
            let p = PathBuf::from(path);
            if p.exists() {
                return Ok(EngineLaunch::Binary(p));
            }
            return Err(ViennaError::Engine(format!(
                "VIENNA_ENGINE_BIN points to nonexistent path: {}",
                p.display()
            )));
        }

        // 2. Bundled binary next to the vienna executable.
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                for candidate in [
                    dir.join("vienna-engine"),
                    dir.join("vienna-engine.exe"),
                    dir.join("engine").join("vienna-engine"),
                    dir.join("engine").join("vienna-engine.exe"),
                ] {
                    if candidate.is_file() {
                        return Ok(EngineLaunch::Binary(candidate));
                    }
                }
                // 3. Bundled python package next to the executable.
                for pkg in [
                    dir.join("engine").join("vienna_engine"),
                    dir.join("vienna_engine"),
                ] {
                    if pkg.join("__main__.py").is_file() || pkg.join("main.py").is_file() {
                        return Ok(EngineLaunch::Module {
                            python: find_python()?,
                            package_dir: pkg.parent().unwrap().to_path_buf(),
                        });
                    }
                }
            }
        }

        // 4. Engine package installed into the Vienna data dir, optionally with
        //    a bundled virtualenv at <data>/engine/venv.
        let engine_root = crate::config::paths::engine_dir();
        let data_engine = engine_root.join("vienna_engine");
        if data_engine.join("__main__.py").is_file() || data_engine.join("main.py").is_file() {
            let python = match bundled_venv_python(&engine_root) {
                Some(p) => p,
                None => find_python()?,
            };
            return Ok(EngineLaunch::Module {
                python,
                package_dir: engine_root,
            });
        }

        // 5. Dev overrides: VIENNA_ENGINE_PYTHON + VIENNA_ENGINE_PATH.
        if let (Ok(py), Ok(pkg)) = (
            std::env::var("VIENNA_ENGINE_PYTHON"),
            std::env::var("VIENNA_ENGINE_PATH"),
        ) {
            let pkg = PathBuf::from(pkg);
            if pkg.join("vienna_engine").join("__main__.py").is_file() {
                return Ok(EngineLaunch::Module {
                    python: PathBuf::from(py),
                    package_dir: pkg,
                });
            }
        }

        // 6. Engine installed as a python module on PATH python.
        if python_has_engine()? {
            return Ok(EngineLaunch::Installed {
                python: find_python()?,
            });
        }

        Err(ViennaError::Engine(
            "Python engine not found. Install Vienna via the install script, or set \
             VIENNA_ENGINE_BIN / place the engine package in the Vienna data directory."
                .to_string(),
        ))
    }

    fn command(&self) -> Command {
        let mut cmd = match self {
            EngineLaunch::Binary(p) => Command::new(p),
            EngineLaunch::Module {
                python,
                package_dir,
            } => {
                let mut c = Command::new(python);
                c.arg("-m").arg("vienna_engine");
                let pp = std::env::var("PYTHONPATH").unwrap_or_default();
                // package_dir holds vienna_engine/; a sibling pylibs/ dir (when
                // present) carries vendored dependencies for system pythons.
                let mut entries = vec![
                    package_dir.display().to_string(),
                    package_dir.join("pylibs").display().to_string(),
                ];
                if !pp.is_empty() {
                    entries.push(pp);
                }
                c.env("PYTHONPATH", entries.join(":"));
                c
            }
            EngineLaunch::Installed { python } => {
                let mut c = Command::new(python);
                c.arg("-m").arg("vienna_engine");
                c
            }
        };
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        cmd
    }
}

/// Look for a bundled virtualenv interpreter inside the engine directory.
fn bundled_venv_python(engine_root: &Path) -> Option<PathBuf> {
    let venv = engine_root.join("venv");
    let candidates = [
        venv.join("bin").join("python3"),
        venv.join("bin").join("python"),
        venv.join("Scripts").join("python.exe"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

fn find_python() -> Result<PathBuf> {
    for candidate in ["python3", "python"] {
        if let Ok(out) = std::process::Command::new(candidate)
            .arg("--version")
            .output()
        {
            if out.status.success() {
                return Ok(PathBuf::from(candidate));
            }
        }
    }
    Err(ViennaError::Engine(
        "python3 not found; the Vienna engine requires Python 3.12+".to_string(),
    ))
}

fn python_has_engine() -> Result<bool> {
    let python = find_python()?;
    let out = std::process::Command::new(python)
        .args(["-c", "import vienna_engine"])
        .output()?;
    Ok(out.status.success())
}

struct Pending {
    tx: oneshot::Sender<Result<Value>>,
}

/// A managed Python engine subprocess speaking newline-delimited JSON.
pub struct Engine {
    launch: EngineLaunch,
    stdin: Arc<Mutex<tokio::process::ChildStdin>>,
    pending: Arc<Mutex<HashMap<String, Pending>>>,
    child: Arc<Mutex<Child>>,
    stderr_tail: Arc<Mutex<String>>,
}

impl Engine {
    pub async fn spawn() -> Result<Self> {
        let launch = EngineLaunch::resolve()?;
        tracing::info!(?launch, "launching vienna engine");
        let mut child = launch
            .command()
            .spawn()
            .map_err(|e| ViennaError::Engine(format!("failed to start engine: {e}")))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| ViennaError::Engine("engine stdin unavailable".into()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| ViennaError::Engine("engine stdout unavailable".into()))?;
        let stderr = child.stderr.take();

        let stdin = Arc::new(Mutex::new(stdin));
        let pending: Arc<Mutex<HashMap<String, Pending>>> = Arc::new(Mutex::new(HashMap::new()));
        let child = Arc::new(Mutex::new(child));
        let stderr_tail = Arc::new(Mutex::new(String::new()));

        // stderr drain: keep a tail for diagnostics, never parse it.
        if let Some(err) = stderr {
            let tail = stderr_tail.clone();
            tokio::spawn(async move {
                let mut lines = BufReader::new(err).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    tracing::debug!(target: "engine.stderr", "{line}");
                    let mut t = tail.lock().await;
                    t.push_str(&line);
                    t.push('\n');
                    if t.len() > 8192 {
                        let cut = t.len() - 8192;
                        t.drain(..cut);
                    }
                }
            });
        }

        // stdout reader: dispatch responses to pending requests.
        {
            let pending = pending.clone();
            let child = child.clone();
            tokio::spawn(async move {
                let mut lines = BufReader::new(stdout).lines();
                loop {
                    match lines.next_line().await {
                        Ok(Some(line)) => {
                            if let Ok(msg) = serde_json::from_str::<Value>(&line) {
                                if let Some(id) = msg.get("id").and_then(|v| v.as_str()) {
                                    let p = pending.lock().await.remove(id);
                                    if let Some(p) = p {
                                        let _ = p.tx.send(parse_response(msg));
                                    }
                                }
                            } else {
                                tracing::warn!(target: "engine", "non-JSON line on engine stdout");
                            }
                        }
                        Ok(None) => break,
                        Err(e) => {
                            tracing::warn!(target: "engine", "stdout read error: {e}");
                            break;
                        }
                    }
                }
                // Engine exited: fail all pending requests.
                let mut map = pending.lock().await;
                for (_, p) in map.drain() {
                    let _ =
                        p.tx.send(Err(ViennaError::Engine("engine process exited".into())));
                }
                drop(child);
            });
        }

        Ok(Self {
            launch,
            stdin,
            pending,
            child,
            stderr_tail,
        })
    }

    /// Send a request and await the response.
    pub async fn request(&self, method: &str, params: Value) -> Result<Value> {
        self.request_timeout(method, params, Duration::from_secs(120))
            .await
    }

    pub async fn request_timeout(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value> {
        let id = next_id();
        let (tx, rx) = oneshot::channel();
        self.pending.lock().await.insert(id.clone(), Pending { tx });

        let frame = json!({
            "v": PROTOCOL_VERSION,
            "id": id,
            "method": method,
            "params": params,
        });
        let mut line = serde_json::to_string(&frame)
            .map_err(|e| ViennaError::Protocol(format!("serialize: {e}")))?;
        line.push('\n');

        {
            let mut stdin = self.stdin.lock().await;
            stdin
                .write_all(line.as_bytes())
                .await
                .map_err(|e| ViennaError::Engine(format!("engine write failed: {e}")))?;
            stdin
                .flush()
                .await
                .map_err(|e| ViennaError::Engine(format!("engine flush failed: {e}")))?;
        }

        match tokio::time::timeout(timeout, rx).await {
            Ok(Ok(res)) => res,
            Ok(Err(_)) => Err(ViennaError::Engine("engine response channel closed".into())),
            Err(_) => {
                self.pending.lock().await.remove(&id);
                Err(ViennaError::Engine(format!(
                    "engine request '{method}' timed out after {}s",
                    timeout.as_secs()
                )))
            }
        }
    }

    /// Convenience: request expecting {"result": ...} envelope.
    pub async fn call(&self, method: &str, params: Value) -> Result<Value> {
        self.request(method, params).await
    }

    pub async fn shutdown(self) {
        let _ = self
            .request_timeout("shutdown", json!({}), Duration::from_secs(5))
            .await;
        let mut child = self.child.lock().await;
        let _ = child.start_kill();
        let _ = child.wait().await;
    }

    pub async fn stderr_tail(&self) -> String {
        self.stderr_tail.lock().await.clone()
    }

    pub fn launch_description(&self) -> String {
        format!("{:?}", self.launch)
    }
}

fn parse_response(msg: Value) -> Result<Value> {
    if msg.get("v").and_then(|v| v.as_u64()) != Some(PROTOCOL_VERSION as u64) {
        return Err(ViennaError::Protocol(format!(
            "unsupported protocol version in response: {}",
            msg.get("v").unwrap_or(&Value::Null)
        )));
    }
    match msg.get("ok").and_then(|v| v.as_bool()) {
        Some(true) => Ok(msg.get("result").cloned().unwrap_or(Value::Null)),
        Some(false) => {
            let err = msg.get("error").cloned().unwrap_or(json!({}));
            let code = err.get("code").and_then(|c| c.as_str()).unwrap_or("error");
            let message = err
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("unknown engine error");
            Err(match code {
                "not_configured" => ViennaError::NotConfigured(message.to_string()),
                "auth_required" => ViennaError::AuthRequired(message.to_string()),
                "integration" => ViennaError::Integration(message.to_string()),
                "network" => ViennaError::Network(message.to_string()),
                "protocol" => ViennaError::Protocol(message.to_string()),
                _ => ViennaError::Engine(format!("{code}: {message}")),
            })
        }
        None => Err(ViennaError::Protocol("response missing 'ok' field".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ok_response() {
        let v = parse_response(json!({"v":1,"id":"x","ok":true,"result":{"a":1}})).unwrap();
        assert_eq!(v["a"], 1);
    }

    #[test]
    fn parse_error_response_maps_codes() {
        let e = parse_response(json!({
            "v":1,"id":"x","ok":false,
            "error":{"code":"not_configured","message":"no model"}
        }))
        .unwrap_err();
        assert!(matches!(e, ViennaError::NotConfigured(_)));

        let e = parse_response(json!({
            "v":1,"id":"x","ok":false,
            "error":{"code":"auth_required","message":"login needed"}
        }))
        .unwrap_err();
        assert!(matches!(e, ViennaError::AuthRequired(_)));
    }

    #[test]
    fn parse_rejects_wrong_version() {
        let e = parse_response(json!({"v":99,"ok":true,"result":{}})).unwrap_err();
        assert!(matches!(e, ViennaError::Protocol(_)));
    }
}

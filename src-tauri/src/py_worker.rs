use std::sync::{LazyLock, Mutex};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use tauri::AppHandle;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const WORKER_SCRIPT: &str = r#"
import sys, json, os
base_dir = os.path.dirname(__file__)
sys.path.insert(0, os.path.join(base_dir, 'yt_dlp_pkg'))
import yt_dlp

def handle(req):
    url = req.get('url', '')
    flat = req.get('flat', False)
    cookies_browser = req.get('cookies_browser', '')
    cookies_file = req.get('cookies_file', '')
    deno_path = req.get('deno_path', '')
    plugins_dir = req.get('plugins_dir', '')
    playlist_end = req.get('playlist_end', 0)

    opts = {
        'quiet': True,
        'no_warnings': True,
        'nocheckcertificate': True,
        'extract_flat': 'in_playlist' if flat else False,
        'skip_download': True,
    }
    if plugins_dir and os.path.exists(plugins_dir):
        opts['plugin_dirs'] = [plugins_dir]
    if playlist_end > 0:
        opts['playlistend'] = playlist_end
    if deno_path and os.path.exists(deno_path):
        opts['js_runtimes'] = {'deno': {'path': deno_path}}
    if cookies_browser:
        opts['cookiesfrombrowser'] = (cookies_browser,)
    elif cookies_file and os.path.exists(cookies_file):
        opts['cookiefile'] = cookies_file
    else:
        opts['extractor_args'] = {'youtube': {'player_client': ['default', '-web_safari']}}

    with yt_dlp.YoutubeDL(opts) as ydl:
        info = ydl.extract_info(url, download=False)
        return ydl.sanitize_info(info)

for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    try:
        req = json.loads(line)
        data = handle(req)
        sys.stdout.write(json.dumps({'ok': True, 'data': data}, ensure_ascii=False) + '\n')
    except Exception as e:
        sys.stdout.write(json.dumps({'ok': False, 'error': str(e)}, ensure_ascii=False) + '\n')
    sys.stdout.flush()
"#;

struct WorkerProcess {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

static PY_WORKER: LazyLock<Mutex<Option<WorkerProcess>>> = LazyLock::new(|| Mutex::new(None));

#[derive(Serialize)]
struct WorkerRequest<'a> {
    url: &'a str,
    flat: bool,
    cookies_browser: &'a str,
    cookies_file: &'a str,
    deno_path: &'a str,
    plugins_dir: &'a str,
    playlist_end: usize,
}

#[derive(Deserialize)]
struct WorkerResponse {
    ok: bool,
    data: Option<Value>,
    error: Option<String>,
}

pub fn get_python_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let bin_dir = crate::tools::get_bin_dir(app)?;
    Ok(bin_dir.join("python"))
}

pub fn is_python_worker_installed(app: &AppHandle) -> bool {
    if let Ok(py_dir) = get_python_dir(app) {
        return py_dir.join("python.exe").exists() && py_dir.join("yt_dlp_pkg").join("yt_dlp").exists();
    }
    false
}

pub fn restart_worker() {
    let mut guard = PY_WORKER.lock().unwrap();
    if let Some(mut wp) = guard.take() {
        let _ = wp.child.kill();
    }
}
pub fn query_ytdlp(
    app: &AppHandle,
    url: &str,
    flat: bool,
    cookies_source: Option<&str>,
    cookies_file: Option<&str>,
    playlist_end: usize,
) -> Option<Result<Value, String>> {
    if !is_python_worker_installed(app) {
        return None;
    }

    let bin_dir = crate::tools::get_bin_dir(app).ok()?;
    let py_dir = bin_dir.join("python");
    let py_exe = py_dir.join("python.exe");
    let worker_py = py_dir.join("dvm_worker.py");
    let deno_path = bin_dir.join("deno.exe");
    let plugins_dir = bin_dir.join("yt-dlp-plugins");

    let _ = std::fs::write(&worker_py, WORKER_SCRIPT);

    let mut guard = PY_WORKER.lock().unwrap();
    if guard.is_none() {
        let mut cmd = Command::new(&py_exe);
        cmd.arg("-u").arg(&worker_py);
        cmd.env("PYTHONUTF8", "1");
        cmd.env("PYTHONIOENCODING", "utf-8");
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        #[cfg(windows)]
        cmd.creation_flags(0x08000000);

        if let Ok(mut child) = cmd.spawn() {
            if let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) {
                crate::push_log(app, "INFO", "py-worker", "Persistent Python worker started in RAM", true);
                *guard = Some(WorkerProcess {
                    child,
                    stdin,
                    stdout: BufReader::new(stdout),
                });
            }
        }
    }

    let wp = guard.as_mut()?;
    let c_browser = match cookies_source {
        Some(b @ ("chrome" | "firefox" | "edge" | "brave" | "opera" | "vivaldi")) => b,
        _ => "",
    };
    let c_file = if cookies_source == Some("file") {
        cookies_file.unwrap_or("")
    } else {
        ""
    };

    let req = WorkerRequest {
        url,
        flat,
        cookies_browser: c_browser,
        cookies_file: c_file,
        deno_path: &deno_path.to_string_lossy(),
        plugins_dir: &plugins_dir.to_string_lossy(),
        playlist_end,
    };

    let Ok(mut payload) = serde_json::to_string(&req) else { return None; };
    payload.push('\n');

    if wp.stdin.write_all(payload.as_bytes()).is_err() || wp.stdin.flush().is_err() {
        let _ = wp.child.kill();
        *guard = None;
        return None;
    }

    let mut resp_line = String::new();
    if wp.stdout.read_line(&mut resp_line).unwrap_or(0) == 0 {
        let _ = wp.child.kill();
        *guard = None;
        return None;
    }

    let parsed: WorkerResponse = serde_json::from_str(resp_line.trim()).ok()?;
    if parsed.ok {
        parsed.data.map(Ok)
    } else {
        Some(Err(parsed.error.unwrap_or_else(|| "Worker extraction failed".into())))
    }
}

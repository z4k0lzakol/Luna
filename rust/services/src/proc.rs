//! Programy pomocnicze (git, PowerShell) uruchamiane w tle z limitem czasu.
use std::{io::Read, process::{Command, Stdio}, thread, time::{Duration, Instant}};

/// Bez okna konsoli (Windows).
pub fn no_window(c: &mut Command) -> &mut Command { #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); } c }
fn text(b: Vec<u8>) -> String { luna_base::strip(&String::from_utf8_lossy(&b).replace("\r\n", "\n").replace('\r', "\n")).to_owned() }
/// `subprocess.run(…, capture_output=True, timeout=…)`: (kod, wyjście, błędy) – teksty bez białych znaków na brzegach.
pub fn run(c: &mut Command, timeout: Duration) -> Result<(i32, String, String), String> {
    let mut p = c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    fn drain(r: Option<impl Read + Send + 'static>) -> thread::JoinHandle<Vec<u8>> { thread::spawn(move || { let mut b = vec![]; if let Some(mut r) = r { let _ = r.read_to_end(&mut b); } b }) }
    let (o, e) = (drain(p.stdout.take()), drain(p.stderr.take())); let end = Instant::now() + timeout;
    let code = loop {
        match p.try_wait() {
            Ok(Some(s)) => break s.code().unwrap_or(-1), Err(e) => return Err(e.to_string()),
            Ok(None) if Instant::now() >= end => { let _ = p.kill(); let _ = p.wait(); return Err(format!("przekroczono limit czasu ({} s)", timeout.as_secs())); }
            Ok(None) => thread::sleep(Duration::from_millis(20)),
        }
    };
    Ok((code, text(o.join().unwrap_or_default()), text(e.join().unwrap_or_default())))
}

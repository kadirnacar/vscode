use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use tauri::Manager;
use url::Url;

use super::process::ServerProcess;
use super::PROCESS_POLL_INTERVAL;

pub(crate) fn stream_server_output<R: io::Read>(
    stream_name: &'static str,
    stream: R,
    mut log: File,
    port_sender: mpsc::Sender<u16>,
) {
    let reader = BufReader::new(stream);
    for line in reader.lines() {
        match line {
            Ok(line) => {
                let _ = writeln!(log, "{line}");
                let _ = log.flush();
                if let Some(port) = parse_listening_port(&line) {
                    let _ = port_sender.send(port);
                }
            }
            Err(error) => {
                let _ = writeln!(log, "[stream-reader-error:{stream_name}] {error}");
                let _ = log.flush();
                break;
            }
        }
    }
    let _ = writeln!(log, "[stream-closed:{stream_name}]");
    let _ = log.flush();
}

pub(crate) fn parse_listening_port(line: &str) -> Option<u16> {
    const AGENT_MARKER: &str = "Extension host agent listening on ";
    const BOUND_MARKER: &str = "Server bound to ";
    const WEB_UI_MARKER: &str = "Web UI available at ";

    if let Some((_, suffix)) = line.rsplit_once(AGENT_MARKER) {
        return parse_port_token(suffix);
    }

    if let Some((_, suffix)) = line.rsplit_once(BOUND_MARKER) {
        return parse_port_token(suffix);
    }

    if let Some((_, suffix)) = line.rsplit_once(WEB_UI_MARKER) {
        let address = suffix
            .split_whitespace()
            .next()?
            .trim_end_matches(|ch: char| matches!(ch, '.' | ',' | ';'));
        let url = Url::parse(address).ok()?;
        return url.port().filter(|port| *port != 0);
    }

    None
}

pub(crate) fn parse_port_token(suffix: &str) -> Option<u16> {
    let token = suffix.trim().split_whitespace().next()?;
    let port_text = token
        .rsplit(':')
        .next()
        .unwrap_or(token)
        .trim_end_matches(|ch: char| matches!(ch, ')' | ',' | ';'));
    port_text.parse::<u16>().ok().filter(|port| *port != 0)
}

pub(crate) fn wait_for_server_port(
    receiver: &mpsc::Receiver<u16>,
    app_handle: &tauri::AppHandle,
    timeout: Duration,
) -> io::Result<u16> {
    let started = Instant::now();
    loop {
        let remaining = timeout.saturating_sub(started.elapsed());
        if remaining.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("server did not report a listening port within {timeout:?}"),
            ));
        }

        match receiver.recv_timeout(remaining.min(PROCESS_POLL_INTERVAL)) {
            Ok(port) => return Ok(port),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if let Some(status) = server_exit_status(app_handle)? {
                    return Err(io::Error::other(format!(
                        "server launcher exited before reporting a listening port: {status}"
                    )));
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let status = server_exit_status(app_handle)?
                    .map(|status| format!("process exit status: {status}"))
                    .unwrap_or_else(|| "launcher process is still running".to_string());
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    format!("server stdout and stderr closed before a listening port was reported ({status})"),
                ));
            }
        }
    }
}

fn server_exit_status(
    app_handle: &tauri::AppHandle,
) -> io::Result<Option<std::process::ExitStatus>> {
    let Some(state) = app_handle.try_state::<ServerProcess>() else {
        return Ok(None);
    };
    state.try_wait()
}

pub(crate) fn wait_for_tcp_listener(port: u16, timeout: Duration) -> io::Result<()> {
    let started = Instant::now();
    let address = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    loop {
        match TcpStream::connect_timeout(&address, Duration::from_millis(300)) {
            Ok(stream) => {
                drop(stream);
                return Ok(());
            }
            Err(error) if started.elapsed() < timeout => {
                let _ = error;
                thread::sleep(Duration::from_millis(100));
            }
            Err(error) => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!("server reported port {port}, but HTTP listener did not become reachable: {error}"),
                ));
            }
        }
    }
}

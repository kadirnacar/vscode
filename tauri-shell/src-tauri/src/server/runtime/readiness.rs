use std::io;
use std::net::TcpStream;
use std::thread;
use std::time::{Duration, Instant};
#[cfg(test)]
use url::Url;

#[cfg(test)]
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

#[cfg(test)]
pub(crate) fn parse_port_token(suffix: &str) -> Option<u16> {
    let token = suffix.trim().split_whitespace().next()?;
    let port_text = token
        .rsplit(':')
        .next()
        .unwrap_or(token)
        .trim_end_matches(|ch: char| matches!(ch, ')' | ',' | ';'));
    port_text.parse::<u16>().ok().filter(|port| *port != 0)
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

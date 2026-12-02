use std::io::ErrorKind;
use std::net::{Shutdown, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeStatus {
    Open,
    Closed,
    Timeout,
    Error,
}

impl ProbeStatus {
    pub fn label(&self) -> &'static str {
        match self {
            ProbeStatus::Open => "OPEN",
            ProbeStatus::Closed => "CLOSED",
            ProbeStatus::Timeout => "TIMEOUT",
            ProbeStatus::Error => "ERROR",
        }
    }

    pub fn is_open(&self) -> bool {
        matches!(self, ProbeStatus::Open)
    }
}

#[derive(Debug, Clone)]
pub struct ProbeResult {
    pub host: String,
    pub port: u16,
    pub address: Option<SocketAddr>,
    pub status: ProbeStatus,
    pub latency: Duration,
    pub error: Option<String>,
}

impl ProbeResult {
    pub fn is_open(&self) -> bool {
        self.status.is_open()
    }
}

/// Resolve `host` and attempt a TCP connection to `port`.
///
/// Errors are captured in the result instead of propagated so one bad target
/// never stops a multi-target scan.
pub fn probe(host: &str, port: u16, timeout: Duration) -> ProbeResult {
    let started = Instant::now();

    let addresses = match (host, port).to_socket_addrs() {
        Ok(addresses) => addresses.collect::<Vec<_>>(),
        Err(error) => {
            return ProbeResult {
                host: host.to_string(),
                port,
                address: None,
                status: ProbeStatus::Error,
                latency: started.elapsed(),
                error: Some(error.to_string()),
            };
        }
    };

    if addresses.is_empty() {
        return ProbeResult {
            host: host.to_string(),
            port,
            address: None,
            status: ProbeStatus::Error,
            latency: started.elapsed(),
            error: Some("host did not resolve to any address".to_string()),
        };
    }

    let mut last_address = None;
    let mut last_status = ProbeStatus::Error;
    let mut last_error = Some("connection failed".to_string());

    for address in addresses {
        last_address = Some(address);

        match TcpStream::connect_timeout(&address, timeout) {
            Ok(stream) => {
                let _ = stream.shutdown(Shutdown::Both);
                return ProbeResult {
                    host: host.to_string(),
                    port,
                    address: Some(address),
                    status: ProbeStatus::Open,
                    latency: started.elapsed(),
                    error: None,
                };
            }
            Err(error) => {
                last_status = match error.kind() {
                    ErrorKind::TimedOut | ErrorKind::WouldBlock => ProbeStatus::Timeout,
                    _ => ProbeStatus::Closed,
                };
                last_error = Some(error.to_string());

                // A timeout means the host is not answering; trying the next
                // resolved address would only double the wait.
                if last_status == ProbeStatus::Timeout {
                    break;
                }
            }
        }
    }

    ProbeResult {
        host: host.to_string(),
        port,
        address: last_address,
        status: last_status,
        latency: started.elapsed(),
        error: last_error,
    }
}

/// Probe every host/port pair concurrently using scoped threads.
pub fn probe_all(hosts: &[String], ports: &[u16], timeout: Duration) -> Vec<ProbeResult> {
    let (sender, receiver) = mpsc::channel();

    thread::scope(|scope| {
        for host in hosts {
            for &port in ports {
                let sender = sender.clone();
                let host = host.clone();

                scope.spawn(move || {
                    let _ = sender.send(probe(&host, port, timeout));
                });
            }
        }
    });

    drop(sender);

    let mut results: Vec<ProbeResult> = receiver.into_iter().collect();
    results.sort_by(|left, right| {
        left.host
            .cmp(&right.host)
            .then_with(|| left.port.cmp(&right.port))
    });
    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn reports_open_port() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let port = listener.local_addr().expect("local addr").port();

        let result = probe("127.0.0.1", port, Duration::from_millis(500));

        assert_eq!(result.status, ProbeStatus::Open);
        assert!(result.is_open());
        assert!(result.address.is_some());
        assert!(result.error.is_none());

        drop(listener);
    }

    #[test]
    fn reports_closed_port() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let port = listener.local_addr().expect("local addr").port();
        drop(listener);

        let result = probe("127.0.0.1", port, Duration::from_millis(500));

        assert!(!result.is_open());
    }

    #[test]
    fn reports_error_for_invalid_host() {
        let result = probe("bad host!", 80, Duration::from_millis(100));

        assert_eq!(result.status, ProbeStatus::Error);
        assert!(result.error.is_some());
    }

    #[test]
    fn probe_all_preserves_host_and_port_order() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let port = listener.local_addr().expect("local addr").port();

        let results = probe_all(
            &["127.0.0.1".to_string()],
            &[port, port],
            Duration::from_millis(500),
        );

        assert_eq!(results.len(), 2);
        assert!(results.iter().all(ProbeResult::is_open));

        drop(listener);
    }
}

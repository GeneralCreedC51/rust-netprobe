use std::time::Duration;

pub const DEFAULT_PORTS: &str = "22,80,443";
pub const DEFAULT_HOST: &str = "127.0.0.1";
pub const DEFAULT_TIMEOUT_MS: u64 = 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub hosts: Vec<String>,
    pub ports: Vec<u16>,
    pub timeout: Duration,
    pub json: bool,
    pub help: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hosts: vec![DEFAULT_HOST.to_string()],
            ports: parse_ports(DEFAULT_PORTS).expect("default ports are valid"),
            timeout: Duration::from_millis(DEFAULT_TIMEOUT_MS),
            json: false,
            help: false,
        }
    }
}

impl Config {
    pub fn parse<I>(args: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = String>,
    {
        let mut config = Config::default();
        let mut hosts = Vec::new();
        let mut ports = None;
        let mut timeout = None;
        let mut iter = args.into_iter();

        while let Some(argument) = iter.next() {
            match argument.as_str() {
                "--host" | "-H" => {
                    let value = iter.next().ok_or("--host requires a value")?;
                    hosts.extend(parse_hosts(&value)?);
                }
                "--ports" | "-p" => {
                    let value = iter.next().ok_or("--ports requires a value")?;
                    ports = Some(parse_ports(&value)?);
                }
                "--timeout" | "-t" => {
                    let value = iter.next().ok_or("--timeout requires milliseconds")?;
                    timeout = Some(parse_timeout(&value)?);
                }
                "--json" => config.json = true,
                "--help" | "-h" => config.help = true,
                other if other.starts_with('-') => {
                    return Err(format!("unknown option: {other}"));
                }
                other => hosts.extend(parse_hosts(other)?),
            }
        }

        if !hosts.is_empty() {
            config.hosts = hosts;
        }
        if let Some(ports) = ports {
            config.ports = ports;
        }
        if let Some(timeout) = timeout {
            config.timeout = timeout;
        }

        Ok(config)
    }

    pub fn usage() -> &'static str {
        "netprobe - concurrent TCP port prober

Usage:
  netprobe [HOSTS...] [OPTIONS]

Options:
  -H, --host <HOSTS>       Comma-separated hosts or IPs (default: 127.0.0.1)
  -p, --ports <PORTS>      Comma-separated ports (default: 22,80,443)
  -t, --timeout <MS>       Per-connection timeout in milliseconds (default: 1000)
      --json               Emit JSON instead of a table
  -h, --help               Show this help

Examples:
  netprobe 10.0.0.1 -p 22,80,443
  netprobe --host core-router-01,10.0.0.1 --ports 22,443 --timeout 500
  netprobe example.com -p 443 --json

Exit codes:
  0  every port was open
  1  one or more ports were closed, timed out, or errored
  2  invalid arguments"
    }
}

pub fn parse_hosts(value: &str) -> Result<Vec<String>, String> {
    let hosts: Vec<String> = value
        .split(',')
        .map(str::trim)
        .filter(|host| !host.is_empty())
        .map(ToOwned::to_owned)
        .collect();

    if hosts.is_empty() {
        Err("at least one host is required".to_string())
    } else {
        Ok(hosts)
    }
}

pub fn parse_ports(value: &str) -> Result<Vec<u16>, String> {
    let mut ports = Vec::new();

    for part in value.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }

        let port: u16 = part.parse().map_err(|_| format!("invalid port: {part}"))?;

        if port == 0 {
            return Err("port 0 is not valid".to_string());
        }
        if !ports.contains(&port) {
            ports.push(port);
        }
    }

    if ports.is_empty() {
        Err("at least one port is required".to_string())
    } else {
        Ok(ports)
    }
}

pub fn parse_timeout(value: &str) -> Result<Duration, String> {
    let milliseconds: u64 = value
        .parse()
        .map_err(|_| format!("invalid timeout: {value}"))?;

    if milliseconds == 0 {
        Err("timeout must be greater than zero".to_string())
    } else {
        Ok(Duration::from_millis(milliseconds))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hosts_and_ports() {
        let config = Config::parse(
            [
                "--host",
                "10.0.0.1,core-router-01",
                "--ports",
                "22,80,443",
                "--timeout",
                "500",
            ]
            .map(String::from),
        )
        .expect("valid arguments");

        assert_eq!(config.hosts, vec!["10.0.0.1", "core-router-01"]);
        assert_eq!(config.ports, vec![22, 80, 443]);
        assert_eq!(config.timeout, Duration::from_millis(500));
    }

    #[test]
    fn accepts_positional_hosts() {
        let config =
            Config::parse(["example.com", "-p", "443"].map(String::from)).expect("valid arguments");

        assert_eq!(config.hosts, vec!["example.com"]);
        assert_eq!(config.ports, vec![443]);
    }

    #[test]
    fn deduplicates_ports() {
        assert_eq!(parse_ports("22,22,443").unwrap(), vec![22, 443]);
    }

    #[test]
    fn rejects_invalid_port() {
        assert!(parse_ports("22,not-a-port").is_err());
        assert!(parse_ports("0").is_err());
        assert!(parse_ports("70000").is_err());
    }

    #[test]
    fn rejects_unknown_option() {
        let error = Config::parse(["--wat"].map(String::from)).unwrap_err();
        assert!(error.contains("unknown option"));
    }

    #[test]
    fn rejects_zero_timeout() {
        assert!(parse_timeout("0").is_err());
    }

    #[test]
    fn help_flag_is_recorded() {
        let config = Config::parse(["--help"].map(String::from)).unwrap();
        assert!(config.help);
    }
}

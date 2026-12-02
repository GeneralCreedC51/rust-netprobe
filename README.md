# rust-netprobe (Rust)

A fast, dependency-free TCP port prober written in Rust. It resolves hosts, probes many host/port pairs concurrently with scoped threads, and reports results as a table or JSON.

> **Author:** Cole Scott

## Why this project exists

Port checks are a daily network and systems task. This project demonstrates ownership of a small Rust CLI: argument parsing, DNS resolution, timeout handling, concurrency without external crates, structured output, and unit tests.

## Features

- Concurrent probes using `std::thread::scope` and `mpsc`
- Per-connection timeout via `TcpStream::connect_timeout`
- IPv4 and IPv6 support through `ToSocketAddrs`
- Table output for humans, JSON output for automation
- Distinct statuses: `OPEN`, `CLOSED`, `TIMEOUT`, `ERROR`
- Exit codes suitable for scripts and CI
- No external crates
- 14 unit tests

## Tech stack

- Rust 2021 edition (tested on Rust 1.100)
- Standard library only
- `cargo test` / `cargo build --release`

## Project layout

```
src/
  main.rs     CLI entry point and exit codes
  args.rs     Argument parsing and validation
  probe.rs    DNS resolution, TCP probing, concurrency
  report.rs   Table and JSON rendering
Cargo.toml
```

## Build and test

```bash
cargo build --release
cargo test
```

Expected test result:

```
running 14 tests
...
test result: ok. 14 passed; 0 failed
```

The release binary is written to `target/release/netprobe` (`netprobe.exe` on Windows).

## Usage

```bash
netprobe [HOSTS...] [OPTIONS]
```

| Option | Description |
|---|---|
| `-H, --host <HOSTS>` | Comma-separated hosts or IPs (default `127.0.0.1`) |
| `-p, --ports <PORTS>` | Comma-separated ports (default `22,80,443`) |
| `-t, --timeout <MS>` | Per-connection timeout in milliseconds (default `1000`) |
| `--json` | Emit JSON instead of a table |
| `-h, --help` | Show help |

### Examples

```bash
# Check common ports on a router
netprobe 10.0.0.1 -p 22,80,443

# Check several hosts with a short timeout
netprobe --host core-router-01,10.0.0.1 --ports 22,443 --timeout 500

# Machine-readable output
netprobe example.com -p 443 --json
```

Example table:

```
HOST       PORT  ADDRESS         STATUS   LATENCY
---------  ----  --------------  -------  -------
127.0.0.1  135   127.0.0.1:135   OPEN     22 ms
127.0.0.1  445   127.0.0.1:445   OPEN     1 ms
127.0.0.1  3389  127.0.0.1:3389  TIMEOUT  257 ms

2/3 ports open
```

Example JSON:

```json
{
  "generatedAtUnix": 1796190356,
  "summary": { "total": 1, "open": 1, "closed": 0, "timeout": 0, "error": 0 },
  "results": [
    {
      "host": "example.com",
      "port": 443,
      "address": "[2606:4700:10::6814:179a]:443",
      "status": "OPEN",
      "latencyMs": 51,
      "error": null
    }
  ]
}
```

## Exit codes

| Code | Meaning |
|---|---|
| `0` | Every probed port was open |
| `1` | One or more ports were closed, timed out, or errored |
| `2` | Invalid arguments |

## Design notes

- **Scoped threads, no runtime.** `thread::scope` lets workers borrow the host list safely and guarantees they finish before results are collected.
- **One result per target.** Failures carry an `error` field instead of aborting the run, which makes the tool useful for mixed fleets.
- **Timeout awareness.** The prober stops trying further resolved addresses after a timeout so a dead host does not multiply the wait.
- **Ordered output.** Results are sorted by host and port even though probes finish out of order.
- **Minimal dependency surface.** A network tool that ships without third-party crates is easy to audit.

## Possible next steps

- Add CIDR input and port ranges
- Add UDP and TLS handshake probes
- Add banner grabbing behind an explicit flag
- Add CSV output and a heat-map report
- Add a GitHub Actions matrix for Linux, macOS, and Windows

---

**Cole Scott**

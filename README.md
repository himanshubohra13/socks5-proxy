# socks5-proxy

A **minimal SOCKS5 proxy server** written in Rust using asynchronous I/O powered by [`tokio`](https://tokio.rs/).

---

## What Is This Project?

`socks5-proxy` is a lightweight, from-scratch implementation of the **SOCKS5 protocol** (RFC 1928). It listens on a local TCP port and acts as an intermediary between a SOCKS5-aware client (browser, curl, SSH, etc.) and any upstream TCP destination on the internet.

---

## How It Works

The SOCKS5 handshake follows the standard 3-phase flow:

```
Client                    Proxy (port 1080)             Upstream Server
  |                              |                              |
  |-- [0x05, nMethods, ...]  --> |   (Greeting)                |
  |<-- [0x05, 0x00] ----------- |   (No auth required)        |
  |                              |                              |
  |-- [CONNECT, domain, port] ->|                              |
  |                              |------- TCP Connect -------> |
  |<-- [0x05, 0x00, ...] ------- |   (Success Reply)           |
  |                              |                              |
  |<========= Bidirectional raw byte relay ===================>|
```

### Step-by-step in code

| Step | What happens | Code reference |
|------|-------------|----------------|
| 1 | Bind TCP listener on `127.0.0.1:1080` | `TcpListener::bind` |
| 2 | Accept a client connection, spawn a task | `tokio::spawn` |
| 3 | Read 2-byte SOCKS5 greeting header | `stream.read_exact(&mut header)` |
| 4 | Read the client's supported auth methods | `stream.read_exact(&mut methods)` |
| 5 | Reply "no auth needed" `[0x05, 0x00]` | `stream.write_all` |
| 6 | Read 4-byte CONNECT request + domain + port | `stream.read_u8()` |
| 7 | Open TCP connection to the upstream target | `TcpStream::connect((host, port))` |
| 8 | Send success reply to client | `stream.write_all(&[0x05, 0x00, ...])` |
| 9 | Relay bytes bidirectionally | `tokio::io::copy_bidirectional` |

---

## Prerequisites

| Tool | Version |
|------|---------|
| [Rust toolchain](https://rustup.rs/) | stable (edition 2024) |
| Cargo | ships with Rust |

---

## Setup & Run

```bash
# 1. Clone the repository
git clone https://github.com/himanshubohra13/socks5-proxy
cd socks5-proxy

# 2. Build
cargo build

# 3. Run
cargo run
```

The proxy will start listening on **`127.0.0.1:1080`**.

### Test with curl

```bash
curl --socks5 127.0.0.1:1080 https://example.com
```

### Test with a browser (Firefox example)

1. Open **Settings → Network Settings → Manual proxy configuration**
2. Set **SOCKS Host**: `127.0.0.1`, **Port**: `1080`, type: **SOCKS5**
3. Browse normally — all traffic tunnels through the proxy

---

## Project Structure

```
socks5-proxy/
├── Cargo.toml       # Package manifest & dependencies
├── Cargo.lock       # Locked dependency versions
└── src/
    └── main.rs      # Entire proxy implementation (~65 lines)
```

---

## Dependencies

| Crate | Purpose |
|-------|---------|
| [`tokio`](https://crates.io/crates/tokio) (full features) | Async runtime, TCP I/O, task spawning, bidirectional copy |

---

## Current Limitations

- **Domain (ATYP 0x03) only** — IPv4 (`0x01`) and IPv6 (`0x04`) address types are not handled
- **No authentication** — accepts all clients without credentials
- **No error handling** — panics on unexpected input or connection failures (`.unwrap()` everywhere)
- **No logging framework** — uses raw `println!` for debug output
- **No TLS/HTTPS inspection** — operates as a transparent byte relay only
- **Hardcoded bind address** — `127.0.0.1:1080` is not configurable

---

## Future Scope

### 🔒 Authentication
- Implement SOCKS5 username/password auth (`METHOD 0x02`, RFC 1929)
- Token-based or config-file-driven credentials

### 🌐 Full Address Type Support
- Parse and connect to **IPv4** (`ATYP 0x01`) and **IPv6** (`ATYP 0x04`) addresses alongside the current domain name support

### ⚙️ Configuration
- CLI flags or a config file (`config.toml`) for bind address, port, auth credentials, and connection limits
- Support multiple listening addresses / ports

### 📊 Observability & Logging
- Structured logging via [`tracing`](https://crates.io/crates/tracing) + `tracing-subscriber`
- Per-connection metrics: bytes transferred, latency, upstream host

### 🛡️ Robustness & Error Handling
- Replace all `.unwrap()` calls with proper `Result`/`Error` propagation
- Graceful connection teardown on upstream failure
- Connection timeouts and idle connection cleanup

### 🚦 Traffic Controls
- Per-client rate limiting and bandwidth throttling
- IP allow/deny lists
- Domain-based routing rules (e.g., route `*.internal` to a different upstream)

### 🔗 Upstream Chaining
- Support chaining to another SOCKS5/HTTP proxy (proxy-over-proxy)
- SOCKS5 over TLS for encrypted proxy tunnels

### 🧪 Testing
- Unit tests for each SOCKS5 protocol phase
- Integration tests using a real TCP client
- Fuzz testing for malformed handshake inputs

### 📦 Distribution
- Docker image with minimal base (`scratch` or `alpine`)
- GitHub Actions CI for build + test on push

---

## License

MIT

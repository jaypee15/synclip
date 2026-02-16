# SynClip

A **self-hosted, privacy-first clipboard synchronization system** for Android, Linux, and macOS.

## Features

- ✂️ **Automatic clipboard sync** across all your devices
- 🏠 **LAN-first architecture** - sync directly between devices on the same network
- ☁️ **Server fallback** - seamless sync when devices are remote
- 📜 **Clipboard history** - never lose copied content
- 🔗 **Shareable notes** - convert clipboard content to private, expiring links
- 🔒 **Privacy-focused** - self-hosted, you control your data
- 💾 **SQLite storage** - lightweight, no external database required

## Status

**Current:** v1 MVP - Server foundation with basic WebSocket sync

**Platforms:**
- ✅ Server (Rust + Axum)
- 🚧 Desktop clients (Tauri - Linux/macOS)
- 🚧 Android client

## Quick Start

### Prerequisites

- Rust 1.70+ (`rustup` recommended)
- SQLite 3 (included via sqlx)

### Run the Server

```bash
# Clone the repository
git clone <your-repo-url>
cd synclip

# Build and run
cargo run
```

Server will start on `http://0.0.0.0:3000`

### WebSocket Endpoint

Connect to: `ws://localhost:3000/ws`

**Message format:**
```json
{
  "content": "Your clipboard text",
  "source_device": "device-id"
}
```

## Architecture

### How It Works

```
┌──────────┐      LAN WS       ┌──────────┐
│ Device A │◀────────────────▶│ Device B │
└──────────┘                   └──────────┘
      │                                │
      └────────── Server WS ───────────┘
```

1. **LAN Mode:** Devices discover each other via mDNS and sync directly
2. **Remote Mode:** Devices connect to your self-hosted server
3. **Hybrid:** Server stores history and ensures reliability

### Tech Stack

- **Server:** Rust, Axum, SQLite, WebSockets
- **Desktop:** Tauri (Rust + HTML/CSS/JS)
- **Mobile:** Android (Kotlin or Rust FFI)

## Development

```bash
# Run with debug logging
RUST_LOG=debug cargo run

# Run tests
cargo test

# Check code without building
cargo check

# Format code
cargo fmt

# Lint
cargo clippy
```

## Project Structure

```
synclip/
├── src/
│   ├── main.rs      # Server entry point
│   ├── db.rs        # Database initialization
│   └── ws.rs        # WebSocket handler
├── Cargo.toml       # Dependencies
└── synclip.db       # SQLite database (created on first run)
```

## Roadmap

### Phase 1: Server Foundation ✓
- [x] WebSocket sync
- [x] SQLite persistence
- [x] Broadcast to clients
- [ ] Shareable paste links

### Phase 2: Desktop Clients
- [ ] Tauri app with system tray
- [ ] Clipboard monitoring
- [ ] History viewer
- [ ] Paste creation UI

### Phase 3: LAN Discovery
- [ ] mDNS peer discovery
- [ ] Direct P2P sync
- [ ] Server fallback logic

### Phase 4: Mobile & Security
- [ ] Android client
- [ ] TLS encryption
- [ ] Device authentication
- [ ] Rate limiting

## Configuration

**Server** (via environment or config file):
```bash
SYNCLIP_PORT=3000
SYNCLIP_DB_PATH=sqlite://synclip.db?mode=rwc
SYNCLIP_MAX_CLIPBOARD_SIZE=102400  # 100KB
```

**Clients** (planned):
- Server URL
- Device name
- Sync preferences
- History retention

## Security

**Current v1:**
- Basic WebSocket security
- SQLite local storage
- Server-side validation

**Planned:**
- TLS/HTTPS required
- Device authentication tokens
- End-to-end encryption
- Rate limiting
- Paste expiration

## Contributing

This is currently a personal project, but contributions are welcome!

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests and formatting
5. Submit a pull request

## License

MIT

## FAQ

**Q: Why self-hosted?**  
A: Privacy and control. Your clipboard data never leaves your infrastructure.

**Q: Does it work offline?**  
A: Yes! LAN sync works without internet. History is stored locally.

**Q: What about images/files?**  
A: Planned for v2. v1 focuses on text-only sync.

**Q: Can I use a cloud server?**  
A: Yes! Deploy the Rust server anywhere and point clients to it.

**Q: Is it encrypted?**  
A: TLS in transit (planned). E2E encryption coming in future version.

## Support

- Issues: [GitHub Issues](your-repo/issues)
- Documentation: See `CLAUDE.md` for technical details

---

Built with ❤️ and Rust

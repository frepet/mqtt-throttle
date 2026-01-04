# Agent Guidelines for mqtt-throttle

## Build/Test Commands
- `cargo build` - Build the project
- `cargo test` - Run all tests
- `cargo test <test_name>` - Run single test
- `cargo clippy` - Lint with Clippy
- `cargo fmt` - Format code
- `cargo check` - Check for compilation errors

## Code Style Guidelines
- Use Rust 2024 edition
- Follow standard Rust naming conventions (snake_case for functions/variables, PascalCase for types)
- Use `rustfmt` for formatting (configured via `cargo fmt`)
- Handle errors with `Result<T, E>` types and `?` operator
- Prefer explicit imports over use statements
- Keep functions small and focused
- Use meaningful variable and function names
- Add doc comments for public APIs with `///`

## Project Architecture
- **Stateless design**: All state stored in MQTT with retain flags
- **Small focused files**: Each module has clear separation of concerns
- **Minimal main loop**: Only contains function calls, no complex logic
- **Multi-layout support**: One instance can handle multiple DCC-EX layouts
- **TCP timeout**: 1 second for LAN connections
- **Function support**: Any unsigned integer (no validation)

## Project Structure

```
src/
├── main.rs              # Minimal main loop - just function calls
├── config/              # Environment configuration
│   ├── mod.rs          # Module exports
│   └── env.rs          # Environment variable loading (.env support)
├── error/               # Error handling
│   ├── mod.rs          # Module exports
│   └── types.rs        # Custom error types (AppError enum)
├── logging.rs           # Logging setup with tracing
├── mqtt/                # MQTT client implementation
│   ├── mod.rs          # Module exports
│   ├── client.rs       # MQTT connection and publishing
│   ├── handlers.rs     # MQTT message handling and routing
│   └── topics.rs       # Topic formatting and parsing
├── dccex/               # DCC-EX TCP interface
│   ├── mod.rs          # Module exports
│   ├── connection.rs   # TCP connection to DCC-EX
│   └── commands.rs     # DCC-EX command formatting
└── layout/              # Layout management
    ├── mod.rs          # Module exports
    ├── manager.rs      # Multi-layout connection management
    └── config.rs       # Layout configuration structures
```

## Module Responsibilities

- **config**: Loads MQTT broker settings and throttle ID from environment variables
- **error**: Defines custom error types using thiserror for better error handling
- **logging**: Initializes tracing subscriber with environment filter support
- **mqtt**: Handles MQTT connection, message publishing, and topic parsing
- **dccex**: Manages TCP connections to DCC-EX command stations
- **layout**: Manages multiple layout configurations and DCC-EX connections
- **main**: Minimal entry point - just orchestrates module initialization and event loop

## Dependencies
- rumqttc = "0.24" - MQTT client
- tokio = { version = "1", features = ["full"] } - Async runtime
- serde = { version = "1.0", features = ["derive"] } - Serialization
- dotenvy = "0.15" - Environment loading
- tracing = "0.1" - Logging
- tracing-subscriber = { version = "0.3", features = ["env-filter"] } - Logging subscriber
- anyhow = "1.0" - Error handling
- thiserror = "1.0" - Custom error types

## Topic Structure
- **Commands**: `layout/<layout>/cmd/loco/<addr>/f/<func> <state>`
- **Status**: `layout/<layout>/status/loco/<addr>/f/<func> <state>` (retained)
- **Layout Config**: `layout/<layout>/config/tcp <host:port>` (retained)
- **Throttle Status**: `throttle/<id>/status online/offline` (retained)
- **Errors**: `throttle/<id>/errors <error_message>` (retained)
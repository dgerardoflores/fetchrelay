# FetchRelay

A native API testing client built with Rust and Iced.

## Overview

FetchRelay includes HTTP and WebSocket transport, request collections, scripting, import and export formats, and local storage.

## Requirements

- Rust with support for the 2024 edition
- Platform-specific build dependencies for Iced and the workspace's native libraries
- Git access to the pinned workspace dependencies

## Quick Start

```sh
cargo run --locked
```

To build without the in-app self-update feature

```sh
cargo build --locked --no-default-features
```

## Development

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
```

The [contributing guide](CONTRIBUTING.md) covers commit conventions and review checks.

## Project Structure

- [Workspace crates](crates/) — core, transport, formats, storage and supporting components
- [Application source](src/) — desktop application
- [Documentation](docs/) — project guides

## License and Attribution

Distributed under the [MIT License](LICENSE). Copyright and third-party notices are retained in the repository and [third-party notices](third-party-notices/).

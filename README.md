# PerfReport

PerfReport migrates a Windows-only C++ system report to Rust. It prints logical processors, memory use, uptime, disk use, and the original weighted efficiency score. It uses the first disk reported by sysinfo and reports when no disk is visible. Disk and system readings inside containers depend on the resources the runtime exposes.

## Run locally

Install Rust via rustup. On Windows with the MSVC toolchain, install the Visual Studio C++ build tools. This project uses the sysinfo crate and Cargo.lock for repeatable dependency resolution.

```sh
cargo run --locked
cargo test --locked
```

## Run in Docker

```sh
docker build -t perfreport .
docker run --rm perfreport
```

The GitHub Actions workflow checks formatting, lints, compiles, and runs scoring tests before building and running the container.

## Development notes

The project extends the supplied Rust starter and preserves the original C++ score thresholds. ChatGPT assisted with migration, scoring tests, and documentation.

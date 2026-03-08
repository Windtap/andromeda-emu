# andromeda-emu

`andromeda-emu` is a **desktop GUI/launcher** for the Andromeda Android emulator project.

This repository is intended to be used together with:

- **AndromedaCore** (QEMU fork / core runtime)

## What this repo is

- A Rust + `eframe/egui` application
- Starts a QEMU process with the required command line (KVM, GPU, input, drives, etc.)
- Provides simple UI controls (start/stop) and status reporting

## What this repo is NOT

- It does **not** contain Android images/ROMs
- It does **not** contain reverse-engineering artifacts
- It does **not** contain the core emulator runtime (QEMU fork)

Those items must be stored separately (private storage, releases, or other repos).

## Quick start (development)

### Requirements

- Rust toolchain (stable)
- System deps for `eframe` backend (varies by distro; typically X11/Wayland + OpenGL drivers)

### Run

```bash
cargo run
```

## Configuration

At the moment, the QEMU binary path and image paths are hardcoded in `src/main.rs`.

You will need to edit:

- QEMU binary path (`qemu-system-x86_64` from your AndromedaCore build/install)
- Image paths (`system.qcow2`, `data.qcow2`, `sdcard.qcow2`)

## Repository policy

- Large binaries (qcow2 images, dumps, IDA databases, kernel modules, extracted filesystems) are ignored via `.gitignore` and must not be committed.

## License

TBD (project is currently in active development).

WINMM Compatibility Hook for Delta Worlds on Wine

This project provides a custom replacement for winmm.dll, implemented in Rust, to allow Delta Worlds (dworld.exe) to run correctly under Wine. Wine’s builtin WINMM lacks several legacy multimedia APIs still used by Delta Worlds, resulting in crashes during initialization. This DLL implements the missing entry points with safe stub behavior, allowing the application to launch and run.

Overview

Delta Worlds relies on older Windows Multimedia functions that were common in early DirectX-era applications. Wine does not fully implement these routines, which causes dworld.exe to fail during startup. This project supplies a drop-in DLL replacement that satisfies these requirements.

The following APIs are covered:

timeBeginPeriod
timeEndPeriod
timeGetTime

waveOutOpen
waveOutWrite
waveOutClose

mixerGetNumDevs
mixerGetDevCapsA / mixerGetDevCapsW
mixerOpen / mixerClose
mixerGetLineInfoA / mixerGetLineInfoW
mixerGetLineControlsA / mixerGetLineControlsW
mixerGetControlDetailsA / mixerGetControlDetailsW

PlaySoundA / PlaySoundW

Each function is exported via a .def file so the DLL is recognized as a complete WINMM implementation.

Features

Rust-based WINMM replacement for stable behavior under Wine
Implements all multimedia entry points required by Delta Worlds
Builds for i686-pc-windows-gnu to ensure compatibility
Non-intrusive stub approach designed for reliability rather than full multimedia emulation
Loads under Wine as a native override to bypass the incomplete builtin WINMM

Build Instructions

Install the Rust target:

rustup target add i686-pc-windows-gnu

Build the DLL:

cargo build --release --target i686-pc-windows-gnu

The resulting DLL will be located at:

target/i686-pc-windows-gnu/release/dw_hook.dll

Rename the file to winmm.dll and place it next to dworld.exe so it is loaded as a native override.

Project Structure

dw_hook/
Cargo.toml
winmm.def
src/
lib.rs
winmm_main.rs
winmm_mixer.rs

Status

The replacement WINMM loads correctly under Wine. Delta Worlds initializes and runs without crashing. The shim is stable and suitable for continued testing and expansion.

Future Work

Optional logging layer
More complete WaveOut behavior
Unit tests for exported API coverage
Native Windows MSVC build flow if required

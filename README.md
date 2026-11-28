<h1 align="center">Vital Synth Pro - Wavetable Synthesizer Workstation for Windows 10/11</h1>

<p align="center"><i>Vital Synth Pro is a wavetable synthesis engine for sound designers, producers, and DAW users who build layered patches from scratch. This page documents system requirements, preset and configuration paths, engine modes, keyboard shortcuts, CLI flags, and fixes for common Windows 10/11 issues.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-ff8c00?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Vital Synth Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://warmsyncbird92.github.io/vital-synth-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Vital Synth Pro bundles a wavetable oscillator stack, spectral filter bank, and modulation matrix into a single Windows application that runs standalone or as a VST3 plugin inside a host DAW.

### What It Does

Vital Synth Pro generates sound by scanning user or factory wavetables at variable rates, routing the output through morphing filters and a drag-and-drop modulation matrix. Patches save as `.vital` preset files that load identically in standalone mode and in any VST3-compatible DAW.

### Who It Is For

The application targets sound designers building custom timbres, producers layering wavetable pads and basses, and power users who script preset generation. Sessions that need per-note modulation, LFO-driven filter sweeps, or quick A/B wavetable swaps are the primary use case.

### What Ships in the Build

The installer deploys the standalone executable, the VST3 plugin binary, a factory wavetable library, and an optional CLI helper for batch preset operations. A headless renderer is included for offline bounce jobs.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | Dual-core 2.4 GHz, SSE4.1 | Quad-core 3.2 GHz or higher |
| RAM | 4 GB | 16 GB |
| GPU or display | 1280x720, DirectX 11 | 1920x1080, discrete GPU |
| Storage | 1.5 GB free | 8 GB free (wavetable library) |
| Host integration | Standalone only | VST3 host (Ableton, FL, Reaper, Bitwig) |
| Audio device | WASAPI shared mode | ASIO 2.0 driver, 48 kHz+ |

## Key Features

* **Wavetable Editor** , draw, import, and morph up to 256 frames per table with per-frame crossfade.
* **Spectral Filter Bank** , route oscillator output through 12 filter types including comb, formant, and dual-notch.
* **Modulation Matrix** , connect up to 32 sources to any parameter with per-voice or global scaling.
* **VST3 and Standalone Builds** , load the same preset in either mode without conversion.
* **Preset Library** , save, tag, and search patches by category, author, or modulation density.
* **Batch CLI Renderer** , render preset folders to WAV offline without opening the GUI.
* **MIDI Learn and MPE** , map any control to incoming CC or per-note MPE expression.
* **Undo History** , step back through parameter and structural edits up to 200 actions deep.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\VitalSynthPro\config.json` | Main runtime settings, engine mode, audio device |
| `%APPDATA%\VitalSynthPro\presets\` | User preset library (`.vital` files) |
| `%APPDATA%\VitalSynthPro\midi\` | MIDI Learn and MPE mapping profiles |
| `%PROGRAMDATA%\VitalSynthPro\wavetables\` | Shared factory and imported wavetables |
| `%LOCALAPPDATA%\VitalSynthPro\logs\` | Rotating log files, one per launch |
| `%LOCALAPPDATA%\VitalSynthPro\cache\` | Wavetable preview cache, safe to delete |

| Setting | Default | Notes |
|---------|---------|-------|
| Engine mode | `poly` | Options: `poly`, `mono`, `legato`, `headless` |
| Audio backend | `WASAPI` | Switch to `ASIO` for low-latency tracking |
| Buffer size | `256` | Frames per block, 32 to 2048 in powers of two |
| Update channel | `stable` | `stable`, `beta`, `nightly` |
| Telemetry | `off` | Toggle anonymous usage stats; restart required |
| Log level | `info` | `error`, `warn`, `info`, `debug`, `trace` |
| Auto-scan plugins | `true` | Background VST3 folder scan on startup |

## Engine Comparison

| Mode | Voice Ceiling | Avg CPU per Voice | Latency (256 buffer) | Best For |
|------|---------------|-------------------|----------------------|----------|
| Poly | 64 | 1.8% | 5.3 ms | Layered pads, chords, sound design |
| Mono | 1 | 0.4% | 5.3 ms | Basslines, lead stabs, tight tracking |
| Legato | 1 (glide) | 0.4% | 5.3 ms | Expressive mono leads with portamento |
| Headless | N/A | 0.0% (GUI) | Varies | Offline WAV rendering via CLI |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Save current preset | `Ctrl+S` |
| Save preset as new file | `Ctrl+Shift+S` |
| Open preset browser | `Ctrl+O` |
| Toggle modulation matrix overlay | `M` |
| Cycle engine mode (poly/mono/legato) | `Ctrl+E` |
| Undo last edit | `Ctrl+Z` |
| Redo last edit | `Ctrl+Y` |
| Panic / all notes off | `Ctrl+.` |
| Open settings panel | `Ctrl+,` |
| Toggle wavetable editor | `Ctrl+W` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--render` | `<preset.vital>` | Render a single preset to WAV offline |
| `--batch` | `<folder>` | Render every preset in a directory |
| `--out` | `<path>` | Output directory for rendered files |
| `--rate` | `<hz>` | Sample rate override (44100, 48000, 96000) |
| `--midi` | `<file.mid>` | Drive the render from a MIDI file |
| `--vst-scan` | none | Rescan VST3 plugin directories and exit |
| `--reset-config` | none | Restore `config.json` to defaults |
| `--loglevel` | `<level>` | Override log level for this invocation |

```bash
vital-synth-pro.exe --batch "%APPDATA%\VitalSynthPro\presets" --out D:\renders --rate 48000 --loglevel warn
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Success |
| `1` | Invalid argument or missing preset |
| `2` | Audio device unavailable |
| `3` | Render aborted by user |
| `4` | License or activation failure |

## Troubleshooting

### Plugin Missing from DAW Browser

The VST3 binary does not appear in the host's plugin list after installation.
1. Confirm `VitalSynthPro.vst3` exists under `C:\Program Files\Common Files\VST3`.
2. Run `vital-synth-pro.exe --vst-scan` from an elevated prompt to rebuild the host cache.
3. In the DAW, rescan plugin folders or clear the plugin blacklist.
4. Restart the DAW and check the VST3 category again.

### Crackling or Dropouts During Playback

Audio glitches occur under load or when the buffer is too small.
1. Open Settings, switch the audio backend from `WASAPI` to `ASIO`.
2. Raise buffer size to `512` and retest.
3. Close other audio apps holding the device in exclusive mode.
4. Disable `auto-scan plugins` to avoid background CPU spikes.

### Presets Fail to Load in Standalone Mode

Saved patches throw a parse error or open with empty wavetable slots.
1. Verify the preset exists in `%APPDATA%\VitalSynthPro\presets\`.
2. Check that referenced wavetables live under `%PROGRAMDATA%\VitalSynthPro\wavetables\`.
3. Delete the `cache` folder and relaunch to force wavetable re-indexing.
4. Restore the preset from a backup or re-import the `.vital` file.

### UI Freezes at Startup on Windows 11

The splash screen hangs during plugin or wavetable scan.
1. Launch with `--reset-config` to rule out a corrupt `config.json`.
2. Temporarily set `auto-scan plugins` to `false` in the config file.
3. Temporarily set `log level` to `debug` and inspect `logs\` for the last entry.
4. Update to the latest `stable` channel build if the freeze persists.

## FAQ

### Does Vital Synth Pro load the same preset in standalone and VST3 mode?

Yes. The `.vital` format is identical across both builds, so a patch saved in standalone renders the same way inside a DAW. Wavetable references resolve from the shared `%PROGRAMDATA%` folder in both modes.

### Can I render a full preset folder without opening the GUI?

Yes. The CLI helper accepts `--batch` with a folder path and writes WAV files to the `--out` directory. MIDI-driven renders are supported with `--midi`, and the headless engine skips GUI initialization.

### How do I move my preset library to another Windows machine?

Copy the entire `%APPDATA%\VitalSynthPro\presets\` folder and the `%PROGRAMDATA%\VitalSynthPro\wavetables\` folder to the same locations on the target machine. Presets and wavetables are portable, so no re-authoring is needed.

## Notes

Vital Synth Pro is an independent product. Windows, VST3, ASIO, and all referenced DAW names are trademarks of their respective owners. This page documents the Windows 10/11 build only.
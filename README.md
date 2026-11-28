<h1 align="center">Substance Stager 2026 - Real-Time 3D Scene Staging and Rendering for Windows 10/11</h1>

<p align="center"><i>Substance Stager 2026 is a Windows 10/11 application used by product visualizers, 3D generalists, and marketing render teams to assemble staged scenes from materials, lights, and props. This page documents requirements, configuration paths, engine options, shortcuts, CLI flags, and fixes for common Windows issues.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-4c9a2a?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Substance Stager 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://snowteam49.github.io/substance-stager-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Substance Stager 2026 combines a material-driven scene builder with a physically based real-time viewport and a GPU/CPU offline renderer. Users drag materials onto meshes, place HDR lights and backdrops, and export stills or frame sequences for marketing.

### What It Does

Builds a lit product scene by dragging materials onto imported meshes, positioning area and HDR lights, and swapping backdrops. Renders to PNG, EXR, PSD, and MP4/MOV sequences using either the real-time raster engine or the pathtraced engine.

### Who It Is For

Product photographers and 3D generalists producing catalog and ad imagery, agencies replacing physical studios for iterative concept shots, and pipeline TDs who need a scriptable CLI renderer on Windows render nodes.

### What Ships in the Build

The installer deploys the Stager editor, the `stager-cli.exe` headless renderer, the bundled material and environment library, the Substance 3D asset browser bridge, and the OpenColorIO config for ACES workflows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 or later |
| CPU | 4-core Intel/AMD, SSE4.2 | 8-core or higher, AVX2 |
| RAM | 16 GB | 32 GB (64 GB for 4K pathtrace) |
| GPU | DirectX 12, 4 GB VRAM | NVIDIA RTX 3060 / AMD RX 6700 XT, 8 GB+ VRAM |
| Storage | 25 GB free SSD space | 60 GB NVMe SSD for caches and output |
| Display | 1920x1080, sRGB | 2560x1440 or 4K, 100% sRGB or DCI-P3 |

## Key Features

* **Drag-and-drop material application** , applies any material from the library directly to a selected mesh with correct UV and shading context.
* **Real-time raster viewport** , renders the lit scene interactively at display resolution with IBL and shadow updates.
* **Pathtraced final render** , produces physically accurate stills and sequences with denoise and adaptive sampling.
* **HDR environment staging** , loads .exr/.hdr environments and exposes rotation, intensity, and ground projection controls.
* **Layer-based backdrop system** , builds infinite cyclorama, floor, and product-pedestal setups from parametric primitives.
* **Frame-sequence video export** , writes MP4 or MOV with configurable codec, bitrate, and frame range.
* **Headless CLI rendering** , runs scene files on render nodes without the GUI via `stager-cli.exe`.
* **LUT and OCIO view transforms** , applies ACES or custom OCIO configs to viewport and saved output.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\SubstanceStager2026\preferences.json` | Per-user editor preferences, viewport, and shortcut overrides |
| `%APPDATA%\SubstanceStager2026\workspaces\` | Saved workspace layouts and panel arrangements |
| `%PROGRAMDATA%\SubstanceStager2026\config\render.json` | Machine-wide render defaults (engine, samples, output paths) |
| `%LOCALAPPDATA%\SubstanceStager2026\cache\` | Shader, texture, and IBL conversion cache |
| `%PROGRAMDATA%\SubstanceStager2026\licenses\` | Activation state and offline license tokens |
| `%LOCALAPPDATA%\SubstanceStager2026\logs\stager.log` | Session and CLI render logs |

| Setting | Default | Notes |
|---|---|---|
| Render engine | Raster (Realtime) | Switch to Pathtrace for final frames; per-scene override allowed |
| Pathtrace samples | 256 | Raise to 1024+ for clean HDR output, cost scales linearly |
| Denoiser | OptiX (GPU) | Falls back to OIDN CPU if no RTX-class GPU |
| Update channel | Stable | Options: Stable, Beta, LTS (per-machine in `render.json`) |
| Telemetry | Enabled (anonymous) | Disable in preferences.json or via `--no-telemetry` |
| Log level | info | Set to `debug` for CLI troubleshooting |
| Default color management | ACES 1.3 (OCIO) | Swap config directory for custom pipeline |

## Engine Comparison

| Engine | Max Samples | Relative Render Speed (1080p still) | GPU Dependency | Best For |
|---|---|---|---|---|
| Raster (Realtime) | N/A (viewport) | ~0.2 s per frame | Low | Lookdev, iteration, animation previews |
| Pathtrace GPU | 8192 | ~18 s at 256 samples | High (RTX class) | Final marketing stills, product hero shots |
| Pathtrace CPU | 8192 | ~95 s at 256 samples | None | Render nodes without GPUs, farm fallback |
| Raster + AOV | N/A | ~0.4 s per frame | Medium | Compositing passes with fast turnaround |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open scene | `Ctrl+O` |
| Save scene | `Ctrl+S` |
| Save scene as | `Ctrl+Shift+S` |
| Frame selected object | `F` |
| Frame all objects | `A` |
| Toggle raster/pathtrace viewport | `Shift+R` |
| Render current frame | `Ctrl+R` |
| Render animation | `Ctrl+Shift+R` |
| Apply material to selection | `M` |
| Cycle viewport shading mode | `Z` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--scene` | `<path.sscene>` | Path to the scene file to open or render |
| `--engine` | `raster` \| `pathtrace-gpu` \| `pathtrace-cpu` | Select render engine for the job |
| `--samples` | `<int>` | Override pathtrace sample count |
| `--output` | `<path>` | Output file or directory for stills/sequences |
| `--frames` | `<start>-<end>` | Frame range for animation render |
| `--format` | `png` \| `exr` \| `psd` \| `mp4` | Output format |
| `--denoise` | `on` \| `off` | Enable or disable denoiser pass |
| `--no-telemetry` | none | Disable anonymous usage reporting for this run |

```
stager-cli.exe --scene "C:\scenes\sneaker.sscene" --engine pathtrace-gpu --samples 512 --output "D:\renders\sneaker_hero.exr" --denoise on
```

| Exit Code | Meaning |
|---|---|
| 0 | Render completed successfully |
| 1 | Invalid arguments or unreadable scene |
| 2 | License check failed |
| 3 | Render aborted (GPU error or out of memory) |
| 4 | Output write failure |

## Troubleshooting

### Viewport renders black after loading a scene

Scene loads but the raster viewport shows a black frame, usually from a missing or unlicensed HDR environment.

1. Open the Environment panel and confirm an `.exr` or `.hdr` file is assigned.
2. Verify the file path still exists; moving the asset library breaks absolute paths.
3. Set the environment rotation to 0 and intensity to 1.0 to rule out a lighting override.
4. Switch to Pathtrace once with 16 samples to confirm the scene data is valid.

### Pathtrace render fails with "out of GPU memory"

GPU render aborts partway through the frame at high resolution or sample counts.

1. Lower the render resolution by one step (for example 4K to 2K) and retry.
2. Reduce VRAM pressure: disable OptiX denoise or move denoise to OIDN CPU.
3. Close other GPU-consuming apps (browsers with hardware acceleration, video editors).
4. As a fallback, switch to `--engine pathtrace-cpu` for the final frame.

### `stager-cli.exe` exits with code 2 on a render farm

Headless renders fail the license check while the GUI on the same machine activates fine.

1. Confirm `%PROGRAMDATA%\SubstanceStager2026\licenses\` is readable by the render service account.
2. Run `stager-cli.exe --scene <file> --no-telemetry` interactively once to refresh the offline token.
3. Ensure the service account is not a restricted local account with no profile folder.
4. Re-seat the activation by signing out and in within the GUI, then retry the farm job.

### Material drag-and-drop does nothing on imported meshes

Dragging a material from the library onto a mesh shows no change in the viewport.

1. Confirm the mesh is selected (highlight outline visible) before the drag begins.
2. Check that the mesh has valid UVs; meshes without UVs require a quick unwrap in your DCC tool.
3. Verify the material asset itself is licensed and not a stub from a relocated library.
4. Apply via the `M` shortcut with the mesh selected to rule out a drag-and-drop focus issue.

## FAQ

### Can I run Substance Stager 2026 headless on a Windows Server render node?

Yes. `stager-cli.exe` runs without the GUI on Windows Server 2022 when the Direct3D 12 feature set is present. CPU pathtrace works on nodes with no GPU; GPU pathtrace requires a supported RTX-class card and matching driver.

### Does Stager 2026 share materials with Substance 3D Painter and Designer?

Stager reads the same `.sbsar` material format, so materials exported from Painter or Designer can be dragged into a scene. The asset browser bridge points at the shared Substance 3D library folder under `%PROGRAMDATA%`.

### What output formats are supported for animation?

Frame sequences render to PNG or EXR, and encoded video writes to MP4 (H.264) or MOV. For compositing, use EXR with AOVs enabled in the engine settings; MP4 is intended for review passes only.

## Notes

Substance Stager is a product of Adobe. Windows, DirectX, NVIDIA RTX, and OptiX are trademarks of their respective owners. Bundled materials and environments remain subject to the Adobe Substance 3D license terms shipped with the installer.
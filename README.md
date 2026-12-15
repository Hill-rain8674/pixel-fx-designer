<h1 align="center">Pixel FX Designer - Node-Based Pixel Shader Editor on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3fb950?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Pixel FX Designer - pixel shader editor, node graph effects, sprite frame export, shader preview</i></p>

<p align="center"><img src="./assets/cover.png" alt="Pixel FX Designer on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Open Install Guide</h2>
​
<p align="center">
  <a href="https://hill-rain8674.github.io/pixel-fx-designer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a graph Snapshot panel that stores up to 12 named states per effect and switches between them from the Timeline tab.
* Fixed frame export dropping per-layer blend modes when writing multi-layer PNG sequences to disk.
* Improved live preview throughput on graphs with 40 or more nodes by caching unchained branches between parameter edits.
* Changed the node palette search to match on node category and tag text, not just the node title.
* Bumped the bundled HLSL compiler to the March 2026 build and the AngelScript runtime to 2.38.0.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3.0 | 2026-03-18 | Graph snapshots, palette search update, compiler bump |
| 2026.2.1 | 2026-02-09 | Blend mode export fix, preview cache stability |
| 2026.2.0 | 2026-01-27 | Layer groups, 16-bit LUT import, node timeline scrubbing |
| 2025.4.2 | 2025-11-14 | Faster graph undo, sprite sheet padding options |
| 2025.4.1 | 2025-10-02 | Windows 11 context menu entry, crash fixes |

## Core features

* Build pixel shader effects as layered node graphs with live preview on the canvas.
* Import sprite sheets and preview effects frame by frame against real game art.
* Chain parameter nodes, math nodes, and color nodes into reusable effect groups.
* Export processed frames as PNG sequences or packed sprite sheets with configurable padding.
* Tune shader uniforms on the Timeline tab and scrub the result before committing a change.
* Save graphs as .pfxgraph files and share them as portable presets with embedded textures.
* Run CPU-side LUT and palette passes on the final output alongside GPU shader execution.

## Migration from previous versions

Version 2026.3 opens the .pfxgraph format from 2025.x releases, but graphs saved with the new layer groups are written in format v6, which older builds refuse to load. The node palette layout moved from the left dock to a floating panel, and the old palette width key is ignored on first launch. The bundled HLSL compiler bump can change output on graphs that relied on uninitialized shader registers, so re-check exported frames on those files.

Back up your Documents\Pixel FX Designer\graphs and user_presets folders before upgrading. After install, open Tools > Import Legacy Settings to pull palette layout, timeline bindings, and export presets from the previous config.json, which now lives in %APPDATA%\Pixel FX Designer. Re-save any graph that needed the old LLVM pass order to confirm the new compiler matches your previous exports.

## FAQ

### Why does an older .pfxgraph file prompt for conversion on open?

Graphs written before 2025.4 used flat layer records; 2026.3 converts them to the grouped format on first open and writes a backup with a .bak suffix next to the original.

### Can I run the shader preview without a dedicated GPU?

The preview falls back to software execution when no shader-capable adapter is detected, which is slower on large graphs but produces identical frames for export.
​
### How do layer groups affect sprite frame export?

Groups are flattened in order unless you enable per-group output in the Export dialog, which writes one sequence or sheet per group with its own naming prefix.

### Where do shared presets go if I keep graphs in a custom folder?

Point the graphs location setting at your folder and presets follow it; only the export presets and timeline bindings stay under %APPDATA%.

## Notes

Windows is a trademark of Microsoft Corporation. HLSL, AngelScript, and PNG references belong to their respective projects. Pixel FX Designer is not affiliated with Microsoft, Unity, or Unreal Engine. Export behavior can differ across GPU drivers, so validate sprite sheets on your target build.

<!-- m:36bb80f2eb -->


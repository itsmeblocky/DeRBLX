<div align="center">
  <img src="DeRBLXExtra.png" alt="DeRBLX Logo" width="160" height="160" />

  # DeRBLX

  **A Native Rust Roblox `.rbxl` / `.rbxlx` Place Runtime, 1:1 Studio PGS Physics Solver & Cross-Platform 3D/2D Engine**

  <p>
    <a href="https://github.com/itsmeblocky/DeRBLX/stargazers">
      <img src="https://img.shields.io/github/stars/itsmeblocky/DeRBLX?style=for-the-badge&logo=github&label=Stars&color=ff4500" alt="GitHub Stars" />
    </a>
    <a href="https://github.com/itsmeblocky/DeRBLX/network/members">
      <img src="https://img.shields.io/github/forks/itsmeblocky/DeRBLX?style=for-the-badge&logo=github&label=Forks&color=1e50ff" alt="GitHub Forks" />
    </a>
    <a href="https://github.com/itsmeblocky/DeRBLX/watchers">
      <img src="https://img.shields.io/github/watchers/itsmeblocky/DeRBLX?style=for-the-badge&logo=github&label=Watchers%20%2F%20Likes&color=7b42f6" alt="GitHub Watchers / Likes" />
    </a>
    <a href="https://github.com/itsmeblocky/DeRBLX">
      <img src="https://komarev.com/ghpvc/?username=itsmeblocky-DeRBLX&label=Views&color=00a2ff&style=for-the-badge" alt="Repository Views" />
    </a>
  </p>

  <p>
    <a href="https://github.com/itsmeblocky/DeRBLX/issues">
      <img src="https://img.shields.io/github/issues/itsmeblocky/DeRBLX?style=flat-square&logo=github&label=Open%20Issues" alt="GitHub Issues" />
    </a>
    <a href="https://github.com/itsmeblocky/DeRBLX/pulls">
      <img src="https://img.shields.io/github/issues-pr/itsmeblocky/DeRBLX?style=flat-square&logo=github&label=Pull%20Requests" alt="GitHub Pull Requests" />
    </a>
    <a href="https://github.com/itsmeblocky/DeRBLX/commits/main">
      <img src="https://img.shields.io/github/last-commit/itsmeblocky/DeRBLX?style=flat-square&logo=git&label=Last%20Commit" alt="Last Commit" />
    </a>
    <a href="https://github.com/itsmeblocky/DeRBLX/graphs/commit-activity">
      <img src="https://img.shields.io/github/commit-activity/m/itsmeblocky/DeRBLX?style=flat-square&logo=github&label=Commits" alt="Commit Activity" />
    </a>
    <img src="https://img.shields.io/github/repo-size/itsmeblocky/DeRBLX?style=flat-square&label=Repo%20Size" alt="Repo Size" />
    <img src="https://img.shields.io/badge/Language-Rust%202021-dea584?style=flat-square&logo=rust" alt="Rust 2021" />
    <img src="https://img.shields.io/badge/Renderer-wgpu%20%28DX12%20%7C%20Metal%20%7C%20Vulkan%29-00a2ff?style=flat-square&logo=webgpu" alt="wgpu Renderer" />
    <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-2ea44f?style=flat-square" alt="Platforms" />
  </p>
</div>

---

## Overview

**DeRBLX** is a modular Rust engine that loads Roblox Studio `.rbxl` (binary) and `.rbxlx` (XML) place files and runs them natively on **Windows**, **macOS**, and **Linux** with:

- **41 Built-In Roblox Services (`derblx-runtime`)**: Full `DataModel` (`game`) and `InstanceTree` hierarchy with `Workspace`, `Players`, `Lighting`, `ReplicatedStorage`, `ReplicatedFirst`, `ServerScriptService`, `ServerStorage`, `StarterGui`, `StarterPack`, `StarterPlayer`, `RunService`, `TweenService`, `UserInputService`, `ContextActionService`, `SoundService`, `PhysicsService`, `CollectionService`, `Debris`, `DataStoreService`, `MemoryStoreService`, `HttpService`, `PathfindingService`, `Teams`, `TextChatService`, `Chat`, `MarketplaceService`, `BadgeService`, `TeleportService`, `ProximityPromptService`, `GuiService`, and more.
- **1:1 Calibrated Roblox Studio PGS Physics**: Verified against real Roblox Studio PGS telemetry (`physics_report_studio.json`) across all 45 `Enum.Material` physical properties, all 5 `PartType` shapes (`Block`, `Ball`, `Cylinder`, `Wedge`, `CornerWedge`), `Adaptive` 60 Hz / 120 Hz / 240 Hz substepping, Euler gyroscopic precession, `WeldConstraint`, and `SpringConstraint`.
- **Full 2D & 3D-Projected UI Engine**: Supports `ScreenGui`, 3D-projected `BillboardGui`, `SurfaceGui`, `Frame`, `ScrollingFrame`, `CanvasGroup`, `TextLabel`, `TextButton`, `TextBox`, `ImageLabel`, `ImageButton`, `UIListLayout`, `UIGridLayout`, `UIPadding`, `UICorner`, `UIStroke`, `UIGradient`, `UIAspectRatioConstraint`, `UIScale`, Z-index sorting, hit-testing, and interactive button signals.
- **Cross-Platform 3D + 2D Renderer (`derblx-renderer`)**: Hardware-accelerated `winit` + `wgpu` renderer (DirectX 12 on Windows, Metal on macOS, Vulkan on Linux) with WGSL shaders, plus a headless pure-Rust 3D Z-buffer + 2D UI software rasterizer fallback.

---

## Workspace Crates

| Crate | Description |
| :--- | :--- |
| `derblx-api-catalog` | Roblox API dump schema, validator, and built-in catalog of 80+ classes & 41 services |
| `derblx-parser` | Native `.rbxl` (binary `<roblox!` + LZ4 chunk decoder/serializer) and `.rbxlx` (XML) place/model parser |
| `derblx-runtime` | `DataModel`, `InstanceTree`, 41 stateful services, 1:1 PGS physics solver, 2D/3D UI layout engine, and Luau runtime bridge |
| `derblx-renderer` | Cross-platform `winit` + `wgpu` 3D & 2D window renderer + headless software 3D Z-buffer renderer |

---

## Quick Start — One-Click to Play (`.rbxl` & `.rbxlx`)

### 1. Click a Button to Play (No Terminal Required)

- **Windows**: Double-click **`Play_DeRBLX.bat`** (or drag-and-drop any `.rbxl` / `.rbxlx` file directly onto `Play_DeRBLX.bat`).
- **macOS**: Double-click **`Play_DeRBLX.command`** in Finder.
- **Linux**: Run **`./play_derblx.sh`**.

Inside the DeRBLX window, the built-in **CoreGui Playbar** (top-right) and **One-Click Place Launcher** (`Tab` key or `PLACES` button) let you:
- **`[ OPEN .RBXL/.RBXLX ]`**: Click to open your OS file picker (`OpenFileDialog` on Windows, `osascript` on macOS, `zenity`/`kdialog` on Linux) and immediately play any `.rbxl` or `.rbxlx` place.
- **`[ > PLAY ]` / `[ || PAUSE ]`**: Click to play or pause the 60 Hz PGS physics simulation.
- **`[ RESTART ]`**: Click to reload the `.rbxl`/`.rbxlx` file from disk, re-run all Luau scripts, and reset all parts.
- **`[ PLACES (N) ]`**: Click to open the visual **One-Click Place Selector** listing every `.rbxl` and `.rbxlx` file in the folder as a clickable **`> PLAY`** button.
- **Drag & Drop**: Drag any `.rbxl`, `.rbxlx`, `.rbxm`, or `.rbxmx` file from your desktop directly into the open DeRBLX window to load and play it immediately.

### 2. Or Launch from CLI (Windows, macOS, Linux)

```bash
# Launch directly into a place (.rbxl or .rbxlx):
cargo run -- DemoPlace.rbxlx

# Launch with the visual One-Click Place Selector modal open:
cargo run -- --launcher

# Pop open the native OS File Dialog to pick a .rbxl / .rbxlx file:
cargo run -- --browse
```

- **Move Camera**: `W` `A` `S` `D` + `E`/`Space` (Up) + `Q`/`Left Shift` (Down)
- **Look Around**: Hold **Right Mouse Button** and drag
- **Zoom**: **Mouse Scroll Wheel**
- **Toggle Place Switcher Menu**: **`Tab`** key or click **`PLACES`** in the top-right bar
- **Interact with UI**: **Left Mouse Button** clicks `TextButton` / `ImageButton` and focuses `TextBox`

### 3. Render Headlessly to a `.ppm` Frame

```bash
cargo run -- DemoPlace.rbxlx --headless
```

### 4. Download Roblox Assets with Authentication (`x-api-key` or `.ROBLOSECURITY`)

```bash
# Using an Open Cloud API Key (https://apis.roblox.com/asset-delivery-api/v1/assetId/{id}):
cargo run -- --download rbxassetid://1818 --api-key YOUR_OPEN_CLOUD_API_KEY

# Using a .ROBLOSECURITY cookie (https://assetdelivery.roblox.com/v2/assetId/{id}):
cargo run -- --download 1818 --cookie YOUR_ROBLOSECURITY_COOKIE --place-id 1818

# Download an asset AND all nested textures/meshes referenced inside its .rbxm/.rbxl wrapper:
cargo run -- --download-recursive 123456789
```

### 5. Run the Test Suite

```bash
cargo test --workspace
```

---

<div align="center">
  <sub>
    <i>Fine print: This project was developed and assisted by AI on <a href="https://arena.ai">arena.ai</a>.</i>
  </sub>
</div>

<p align="center">
  <img src="src/assets/icon.ico" alt="EdenExplorer Icon" width="120" height="120">
</p>

<h1 align="center">EdenExplorer</h1>

<p align="center">
  <a href="https://thetalabs.ca/eden-explorer/">
    <img src="https://img.shields.io/badge/🚀%20LIVE%20NOW!-Official%20Website-2ecc71?style=for-the-badge&link=https://thetalabs.ca/eden-explorer/" alt="Official Website Launched">
  </a>
  <img src="https://img.shields.io/badge/Public%20Beta-Now%20Available-2ecc71?style=for-the-badge" />
</p>

<p align="center">
  <b>Blazing-fast, open-source file manager for Windows 10/11*.</b>
</p>

<p align="center">
  A next-generation file explorer built with Rust and egui,<br>
  focused on performance, efficiency, and modern workflows.
</p>

<p align="center">
  A fast, open-source alternative to Windows File Explorer.
</p>

<p align="center">
  <img src="https://img.shields.io/github/downloads/mtucciarone/EdenExplorer/total?style=for-the-badge&color=5F4B87&labelColor=14161A" />
  <img src="https://img.shields.io/github/v/release/mtucciarone/EdenExplorer?style=for-the-badge&color=5F4B87&labelColor=14161A" />
  <img src="https://img.shields.io/github/license/mtucciarone/EdenExplorer?style=for-the-badge&color=5F4B87&labelColor=14161A" />
  <img src="https://img.shields.io/github/actions/workflow/status/mtucciarone/EdenExplorer/release.yml?style=for-the-badge&color=5F4B87&labelColor=14161A" />
  <img src="https://img.shields.io/github/stars/mtucciarone/EdenExplorer?style=for-the-badge&color=5F4B87&labelColor=14161A" />
</p>

<p align="center">
  <img src="demo.gif" width="664" />
</p>

<p align="center">
  *Various support on Windows 10.
</p>

<h1 align="center"> ⭐ Support</h1>
<p align="center">
  If you like this FOSS project, consider sponsoring
</p>
<p align="center">
  <a href="https://github.com/sponsors/mtucciarone">
    <img src="https://img.shields.io/badge/Sponsor-%E2%9D%A4-5F4B87?style=for-the-badge&labelColor=14161A&logo=github" alt="Sponsor">
  </a>
</p>

<h1 align="center">⚡ Why EdenExplorer?</h1>

<p align="center">
  Windows File Explorer hasn't evolved for modern workflows.<br><br>
  It's slow, inefficient, and built for a different era.
</p>

<p align="center">
  <b>EdenExplorer fixes that.</b>
</p>

<p align="center">
  <b>Powered by direct NT-level filesystem access for maximum performance.</b>
</p>

<br>

<p align="center">
  ⚡ <b>Lightning-fast performance</b> — minimal overhead<br>
  🧠 <b>Efficient by design</b> — Built in Rust for memory safety and speed<br>
  🎯 <b>Minimal, modern UI</b> — Clean, distraction-free interface that just works<br>
  🔓 <b>100% Free & Open Source</b> — No telemetry, no lock-in, no nonsense<br>
  🪶 <b>Lightweight footprint</b> — Uses a fraction of the resources of Explorer<br>
  🧰 <b>Built for daily use</b> — Your new go-to file manager for everything
</p>

<h1 align="center"> 🧩 Built With Modern Technology </h1>

<p align="center">
  🦀 <b>Rust</b> — Safe, fast, and reliable systems programming<br>
  🎨 <a href="https://github.com/emilk/egui/"><b>egui</b></a> — Immediate mode GUI for ultra-responsive interfaces<br>
  🧩 <a href="https://lucide.dev/"><b>Lucide</b></a> — Vendored SVG icons rendered independently of egui fonts<br>
  ⚙️ <b>NT-level filesystem access</b> — Maximum performance, minimal abstraction
</p>

<p align="center">
  <img src="appcomparison.png" width="1536" />
</p>

<h2 align="center">🚀 Getting Started</h2>
<h3 align="center">Download</h3>
<p align="center">
  Grab the latest release from:<br>
  <a href="https://github.com/mtucciarone/EdenExplorer/releases">
    https://github.com/mtucciarone/EdenExplorer/releases
  </a>
</p>
<p align="center">
  Standalone application. Just download and launch — no installation, no setup.
</p>

<p align="center">
  <img src="featureslist.png" width="1536" />
</p>

<h1 align="center">🔌 EdenPlugins - Welcoming 2027</h1>

EdenExplorer supports external Lua plugins through a separate
`eden-plugin-host` process. Plugins are intended for integrations such as
`Everything Search` (https://www.voidtools.com/support/everything/) without coupling external tools to EdenExplorer's main UI or
Rust internals.

The complete plugin reference is in [PLUGINS.md](PLUGINS.md). In short, a
plugin is a directory containing a manifest and Lua entry script:

```text
%LOCALAPPDATA%\ExplorerEden\plugins\everything\
    plugin.toml
    main.lua
```

Example manifest:

```toml
name = "Everything Search"
version = "1.0.0"
entry = "main.lua"
api_version = 1
```

The Lua entry script can register a search provider:

```lua
eden.search.register_provider({
    id = "everything",
    name = "Everything",
    search = function(query)
        return {
            {
                path = "C:/example/result.txt",
                is_dir = false,
                display_name = "result.txt"
            }
        }
    end
})
```

Build both application binaries with:

```powershell
cargo build --bins
```

`cargo run` starts EdenExplorer by default. To run the plugin host directly
while developing a plugin:

```powershell
cargo run --bin eden-plugin-host -- path\to\plugin
```

After starting EdenExplorer, installed plugins and their status are visible in
Settings → Plugins. Plugins can expose commands and context-menu actions, and
Everything results open in a normal EdenExplorer virtual results tab. Plugin
enable/disable changes take effect after restarting EdenExplorer.

## 🗺️ Roadmap

### 🚀 Upcoming Beta Features
- [ ] TBD

## Star History

<a href="https://www.star-history.com/?repos=mtucciarone%2Fedenexplorer&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=mtucciarone/edenexplorer&type=date&theme=dark&legend=top-left&sealed_token=NI5dBaKp_iac6WVxE46Q87Ri_obOUEGRld3AK0tm-wDI4Q-mCBlbqFcK5p1RpdylDEyaAME4_B-EyS3tCik9fMvdUFV5TfBCYtlmdNn1ivy4QWSSQXMGESzTxp438CEXvm1y49Mu2_r0YodXYa_oTaIMKkwsRKnAdRB1VCGBorGKIbqE63fU68LsK6bN" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=mtucciarone/edenexplorer&type=date&legend=top-left&sealed_token=NI5dBaKp_iac6WVxE46Q87Ri_obOUEGRld3AK0tm-wDI4Q-mCBlbqFcK5p1RpdylDEyaAME4_B-EyS3tCik9fMvdUFV5TfBCYtlmdNn1ivy4QWSSQXMGESzTxp438CEXvm1y49Mu2_r0YodXYa_oTaIMKkwsRKnAdRB1VCGBorGKIbqE63fU68LsK6bN" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=mtucciarone/edenexplorer&type=date&legend=top-left&sealed_token=NI5dBaKp_iac6WVxE46Q87Ri_obOUEGRld3AK0tm-wDI4Q-mCBlbqFcK5p1RpdylDEyaAME4_B-EyS3tCik9fMvdUFV5TfBCYtlmdNn1ivy4QWSSQXMGESzTxp438CEXvm1y49Mu2_r0YodXYa_oTaIMKkwsRKnAdRB1VCGBorGKIbqE63fU68LsK6bN" />
 </picture>
</a>

## Keyboard Shortcuts
- F1 - Toggle fullscreen
- Ctrl+Shift+C - Copy selected path
- Ctrl+W - Close current Tab
- Ctrl+T - New Tab
- Ctrl+Tab - Next Tab
- Ctrl+Shift+Tab - Previous Tab
- Ctrl+Shift+N - Create new folder in current directory
- Ctrl+R (F5) - Refresh current directory
- Alt+D - Select the address bar / current directory path
- F2 - Rename current selected file (if any is selected inside the explorer)
- Ctrl+Delete - Permanently delete the current selection (skips the Recycle Bin)
- Alt-Enter - Open current properties of current selected file  (if any is selected inside the explorer)
- Home/End - Scroll to the top or bottom of the current explorer directory and select the first/last object
- Alt + Left Arrow (Backspace) - Navigate backwards
- Alt + Right Arrow (Mouse Button 4) - Navigate forwards
- Alt + Up Arrow (Mouse Button 5) - Navigate upwards
- Enter - If a file is selected, runs the default program


### ✅ Implemented Features Changelog
- [x] **Tabbed interface** with tab management, tab pinning (automatic restore on startup), and navigation
- [x] **Search and filter engine** with real-time file indexing
- [x] **Dark/Light theme switching** with toggle controls
- [x] **Comprehensive navigation** with back/forward/up controls
- [x] **Favorites system** with drag-and-drop support
- [x] **Favorites management** with reset and reorganization capabilities
- [x] **Context menu operations** (cut, copy, paste, rename, delete)
- [x] **Enhanced drive caching** with 30-second cache duration for improved UI performance
- [x] **Optimized icon caching** with metadata-based cache keys and background loading
- [x] **Directory size scanning control** with user setting to enable/disable performance-heavy operations
- [x] **Window size customization** with fullscreen, half-screen, and custom dimension modes
- [x] **Portable device support** for iPhone, Android, and other connected devices
- [x] **Raw/unmounted drive detection** for ISO sticks and Linux partitions
- [x] **Performance benchmarking system** with real-time measurement and comparison tools
- [x] **Drag and drop files/folders** - Move one or more items into folders shown in the item viewer
- [x] **Window management improvements** with proper maximization bounds and minimum size constraints
- [x] **File/Directory filtering** - typing characters automatically start filtering items in the item viewer
- [x] **Windows environment variables PATH support** - Automatically expands Windows PATHs in breadcrumb input
- [x] Drag and drop files into breadcrumb folders and directory tabs
- [x] Enable/Disable Windows shell integration. By enabling, the context menu will populate with default Windows registry context menu items
- [x] New context menu command (Copy Path) with keyboard shortcut of Ctrl+Shift+C
- [x] Column sorting saves across sessions
- [x] Drag and drop files from EdenExplorer into native Operating System (Windows) objects (Desktop, File Explorer, applications, etc.)
- [x] Full navigation history is saved and restored with Back/Forward/Up buttons
- [x] Added English, Indonesian, Japanese, and multi-Chinese language support
- [x] Add folder tags and custom folder colors
- [x] Add toggle for display hidden explorer objects
- [x] Support changing the application font based on the system-installed fonts
- [x] Collapsible sidebar
- [x] Split-pane view in the Explorer
- [x] Explorer view displays objects that have tags applied to them based on the tag color 
- [x] Added native Recycle Bin support
- [x] New Explorer view that displays media files in small/medium/large/extra large format
- [x] Add special icons for Desktop, Downloads, My User Home, Music, Videos, My Documents
- [x] CLI now accepts `::MY_PC::`, `::RECYCLE_BIN::`, `shell:MyComputerFolder`, and `shell:RecycleBinFolder` as valid directories
- [x] Lexicographic multi-column sorting using Shift+Click to add columns to sort rows or Ctrl+Click to remove column sorting
- [x] Directory column sorting, sizing, and view changes persist across sessions
- [x] Add multi-tagging of objects
- [x] Customize default directory view settings
- [x] Customize shortcut keys for various actions
- [x] Remember opened tabs global setting
- [x] Decoupled icon rendering via SVG icons
- [x] Added optional extra action buttons to the toolbar
- [x] EdenExplorer Updates checker
- [x] EdenPlugins Manager
- [x] Decoupled Windows architecture, allowing for easier forking to other Operating Systems 

## License
This project is FOSS, released under the MIT License.

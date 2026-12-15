# Glyph

### A modern, customizable terminal for Linux, macOS, and Windows.

> **Your terminal. Your workflow.**

[![CI](https://github.com/SARATHKUMAR-T/glyph/actions/workflows/ci.yml/badge.svg)](https://github.com/SARATHKUMAR-T/glyph/actions/workflows/ci.yml)

Glyph is a modern terminal emulator built for developers who want more
control over their terminal experience --- from customizable UI and
cursors to remappable shortcuts and split panes.

![Glyph Terminal](docs/images/glyph-hero.png)

[Download Glyph](../../releases/latest) · [Report a Bug](../../issues) ·
[Request a Feature](../../issues)

------------------------------------------------------------------------

## 🆕 What's New in v0.9.1

-   Auto-complete suggestions now line up with the cursor. Before, the dim suggested text could start a little off from where you were typing, and long suggestions drifted to the left

------------------------------------------------------------------------

## What's New in v0.9.0

-   **Auto-complete suggestions.** As you type at the prompt, Glyph shows the likely rest of the command as dim text after the cursor. Press **Tab** to accept it or **Esc** to hide it. When nothing is shown, Tab does your shell's normal completion. Suggestions come from your bash, zsh and fish history (commands you ran in the current folder rank first), files and folders, the subcommands and flags of common tools like git, npm, cargo, docker and kubectl, and hosts from `~/.ssh/config`. Everything stays on your computer. Turn it off in Settings → Auto-complete Suggestions
-   Selecting text and then scrolling keeps the selection on the text you picked. You can start a selection at the bottom, scroll up with the mouse wheel while holding the button, and copy everything in between. Search highlights also stay on their match when you scroll

------------------------------------------------------------------------

## What's New in v0.8.3

-   The **Ctrl+Alt+G** shortcut is sturdier. Glyph checks it every time it starts: if it points to an AppImage that has been moved, renamed or replaced, it is pointed at the copy of Glyph you're running. If Ctrl+Alt+G was taken by another shortcut, Glyph tries again on a later start once the key is free, instead of giving up for good
-   Setting up the shortcut from the AppImage now talks to the desktop's own settings, not the copies bundled inside the AppImage

------------------------------------------------------------------------

## What's New in v0.8.2

-   Press **Ctrl+Alt+G** anywhere to open a new Glyph window, the way Ctrl+Alt+T opens the default terminal (GNOME / Ubuntu). Glyph adds the shortcut the first time it starts and never overwrites a shortcut you already have on Ctrl+Alt+G. To change or remove it, go to Settings → Keyboard → Custom Shortcuts
-   Double-clicking a word selects it again, and triple-clicking selects the whole line. The selection used to disappear as soon as the mouse button was released

------------------------------------------------------------------------

## What's New in v0.8.1

-   Copying a selection dragged backwards (right to left, or bottom to top) no longer drops its first and last characters
-   Preserve Panes workspaces reconnect an `ssh` (or `docker exec` / `kubectl exec`) you started by hand, not only a pane's startup command (Linux and macOS)

------------------------------------------------------------------------

## What's New in v0.8.0

-   Glyph now runs on Windows 10 and 11 (x64): a per-user installer (`.exe`) and an `.msi`
-   On Windows, Glyph starts PowerShell 7 when it's installed, otherwise Windows PowerShell, and opens new terminals in your home folder

------------------------------------------------------------------------

## What's New in v0.7.3

-   Selected text stays readable in every theme, including dark themes where dark or accent-colored text used to fade into the selection
-   Inverse text (status bars, `less` and `man` prompts) is visible again on dark themes

------------------------------------------------------------------------

## What's New in v0.7.2

-   macOS: native red, yellow and green window buttons at the top left, in place of Glyph's own buttons at the top right
-   macOS: windows resize from their edges natively

------------------------------------------------------------------------

## What's New in v0.7.1

-   macOS: the shell starts as a login shell, so Homebrew and other tools set up in `~/.zprofile` are found
-   macOS: new terminals open in your home folder instead of `/`

------------------------------------------------------------------------

## What's New in v0.7.0

-   Glyph now runs on macOS: one universal download for Apple Silicon and Intel Macs (macOS 11 or later)
-   The in-app updater works on macOS too, replacing Glyph.app in place
-   On macOS, new panes and tabs open in the current shell's directory, and close prompts name the running program

------------------------------------------------------------------------

## What's New in v0.6.2

-   Closing a pane or tab with a program still running asks first, naming the program, and closing it kills it
-   Closing a pane or tab now stops its shell instead of leaving it running in the background
-   The tab close button stays on the right edge for saved-workspace tabs

------------------------------------------------------------------------

## What's New in v0.6.1

-   Selected text is now clearly visible in the light themes (Solarized Light, GitHub Light, Paper)
-   Turning the matrix dot background off now removes every dot, including the static grid
-   Pasting clears the current selection highlight

------------------------------------------------------------------------

## What's New in v0.6.0

**Workspaces**

-   **Preserve Panes**: a workspace can reopen on launch and re-run each pane's startup command, reconnecting `ssh`, `docker exec` and similar sessions
-   **If the Connection Drops** (per pane): show a warning with a Restart button, or restart the command automatically once the network is back
-   Edits in Manage Workspaces apply to open tabs right away

**Terminal**

-   Middle-click pastes your current selection, shared with other apps, like a standard Linux terminal
-   Right-click menu with Copy and Paste
-   Rename tabs and panes inline with a pencil button or a double-click
-   Glyph asks before closing the window while programs are still running

**Fixes**

-   Switching tabs no longer flashes a distorted, zoomed-in terminal or stutters
-   Right- and middle-clicks no longer clear the current selection
-   The New Workspace form starts fresh after saving

------------------------------------------------------------------------

## ✨ Features

### 🎨 Three UI Styles

Choose from three visual styles designed around a clean, monochromatic
terminal experience.

### 🖱️ Custom Cursor

Make the cursor yours. Choose the cursor style and control its blink
behavior.

### ⌨️ Remappable Shortcuts

Glyph comes with useful keyboard shortcuts for common terminal actions,
and you can remap them to match your workflow.

### 🔲 Panes

Split your terminal into multiple independent sessions and work
side-by-side without constantly switching windows.

![Glyph Panes](docs/images/glyph-panes.png)

### 🗂️ Workspaces

Save and reopen your entire development environment with one click. Workspaces persist pane split layouts, working directories (CWD), custom pane titles, and automatic startup commands (e.g. `npm run dev`, `cargo run`). Turn on **Preserve Panes** to bring a workspace back every time Glyph starts, and choose per pane what happens if a command loses its network connection: a warning with a Restart button, or an automatic restart.

### 📑 Multiple Tabs

Keep independent terminal sessions organized inside a single Glyph
window.

### 🔎 Terminal Search

Search through your terminal scrollback without leaving your workflow.

### 📋 Clipboard Support

Native copy and paste support for a smoother terminal experience.

### ⚡ Native Terminal

Glyph uses a real PTY and your system shell, providing compatibility
with normal terminal applications rather than simulating a shell.

### 🧱 Shell Integration

OSC 133 shell integration allows Glyph to understand command boundaries
and terminal state.

------------------------------------------------------------------------

## 🎛️ Make Glyph Yours

Glyph gives you control over the visual experience as well as the
terminal itself.

Customize things such as:

-   UI style
-   Matrix background pattern
-   Matrix color
-   Background animation speed
-   Interactive glow
-   Dot opacity
-   Cursor style
-   Cursor blink animation
-   Terminal font
-   Font size
-   Performance monitor

![Glyph Settings](docs/images/glyph-settings.png)

------------------------------------------------------------------------

## ⌨️ Keyboard Shortcuts That Work Your Way

Glyph provides shortcuts for common terminal actions, with support for
remapping them to your preferred key combinations.

Examples include:

-   New terminal
-   Close terminal
-   Next / previous tab
-   Split terminal horizontally
-   Split terminal vertically
-   Close active pane
-   Expand / restore pane
-   Copy
-   Paste
-   Search terminal buffer
-   Select all
-   Toggle settings

![Glyph Keyboard Shortcuts](docs/images/glyph-customization.png)

------------------------------------------------------------------------

## 📦 Installation

Download the latest release:

**[Download Glyph](../../releases/latest)**

### Ubuntu / Debian

Download the `.deb` package from the release assets and install it with:

``` bash
sudo apt install ./Glyph_0.2.0_amd64.deb
```

Then launch **Glyph** from your applications menu.

### AppImage

Download the AppImage and make it executable:

``` bash
chmod +x Glyph_0.2.0_amd64.AppImage
```

Run it:

``` bash
./Glyph_0.2.0_amd64.AppImage
```

### macOS

Download `Glyph_<version>_universal.dmg` (one build for both Apple Silicon and Intel Macs, macOS 11 or later), open it, and drag **Glyph** into **Applications**.

The first time you open it, macOS may say it can't verify the developer. Open **System Settings → Privacy & Security** and click **Open Anyway**, or clear the download flag from a terminal:

``` bash
xattr -dr com.apple.quarantine /Applications/Glyph.app
```

### Windows

Download `Glyph_<version>_x64-setup.exe` and run it. It installs for your user account only, so no admin rights are needed, and fetches Microsoft's WebView2 runtime first if your PC doesn't have it. An `.msi` is also available for managed installs.

The installer isn't code-signed yet, so Windows SmartScreen may show **Windows protected your PC**. Click **More info → Run anyway**.

Glyph starts PowerShell 7 (`pwsh`) when it's installed, otherwise Windows PowerShell.

### RPM

For RPM-based distributions, download the `.rpm` package from the
release assets.

``` bash
sudo rpm -i Glyph-0.2.0-1.x86_64.rpm
```

Or, on distributions using `dnf`:

``` bash
sudo dnf install ./Glyph-0.2.0-1.x86_64.rpm
```

### Current Platform

-   Linux (x86_64, arm64), Ubuntu tested
-   macOS 11+ (Apple Silicon and Intel)
-   Windows 10 and 11 (x64), preview

------------------------------------------------------------------------

## 🛠️ Built With

  -----------------------------------------------------------------------
  Technology                          Purpose
  ----------------------------------- -----------------------------------
  **Rust**                            Native backend, PTY management and
                                      terminal lifecycle

  **Tauri 2**                         Lightweight cross-platform desktop
                                      application framework

  **React**                           Application UI

  **TypeScript**                      Frontend type safety

  **Vite**                            Frontend development and bundling

  **Rust GridEngine +**                Custom VT parser/grid state and a
  **WebGL2/Canvas2D**                  WebGL2 (Canvas2D fallback) renderer
                                      for terminal rendering and interaction

  **portable-pty**                    Native PTY and shell management
  -----------------------------------------------------------------------

------------------------------------------------------------------------

## 🏗️ Architecture

Glyph separates the native terminal layer from the UI layer.

``` text
React / TypeScript
  ├─ Tabs
  ├─ Panes
  ├─ Settings
  ├─ Shortcuts
  └─ WebGL2GridRenderer / CanvasGridRenderer
        │
        │ Tauri IPC (commands + binary frame Channel)
        ▼
Rust / Tauri
  ├─ TerminalManager
  │   ├─ portable-pty
  │   ├─ Reader thread
  │   ├─ Shell lifecycle
  │   └─ OSC 133 parser
  └─ EngineManager
      └─ GridEngine (VT parser, grid + scrollback state)
        │
        ▼
Linux PTY / System Shell
  └─ /bin/bash · /bin/zsh · $SHELL
```

### Terminal flow

1.  React requests a new terminal session through Tauri IPC.
2.  Rust creates a native PTY using `portable-pty` and a matching
    `GridEngine` session.
3.  The user's system shell is launched inside the PTY.
4.  A background Rust reader receives terminal output, feeds it into the
    `GridEngine`, and emits semantic events to the frontend.
5.  A flush thread streams binary damage frames from the `GridEngine`
    over a Tauri `Channel` whenever the grid changes.
6.  `WebGL2GridRenderer` (falling back to `CanvasGridRenderer`) paints
    each frame onto the pane's canvas.
7.  Keyboard input is sent from the frontend through Tauri back to the
    PTY.
8.  PTY resizing is propagated whenever the terminal viewport changes.

The PTY remains the source of truth. React does not emulate the shell or
terminal process.

------------------------------------------------------------------------

## 🔐 Shell Integration

Glyph supports OSC 133 semantic shell integration for detecting command
and prompt boundaries.

Shell integration is opt-in and currently supports Bash and Zsh
integration snippets.

The integration can be installed locally without overwriting existing
shell configuration.

See the project documentation for setup details.

------------------------------------------------------------------------

## 🧪 Development

### Requirements

-   Ubuntu 24.04 or newer
-   Node.js 22.12 or newer
-   Rust stable
-   Cargo
-   Tauri Linux dependencies

Install the common Ubuntu dependencies:

``` bash
sudo apt update
sudo apt install -y build-essential curl wget file libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf
```

Install dependencies:

``` bash
npm install
```

Start the development application:

``` bash
npm run tauri:dev
```

Frontend-only development:

``` bash
npm run dev
```

> The browser-only Vite preview cannot attach to a real PTY because
> Tauri IPC is unavailable in a normal browser tab.

------------------------------------------------------------------------

## ✅ Checks

Run the frontend type check:

``` bash
npm run typecheck
```

Run Rust tests:

``` bash
cargo test --manifest-path src-tauri/Cargo.toml
```

Run Rust checks:

``` bash
cargo check --manifest-path src-tauri/Cargo.toml
```

Build production packages:

``` bash
npm run tauri build
```

------------------------------------------------------------------------

## 🗺️ Roadmap

### Current

-   [x] Linux terminal support
-   [x] Native PTY
-   [x] Multiple tabs
-   [x] Terminal panes
-   [x] Three UI styles
-   [x] Cursor customization
-   [x] Remappable keyboard shortcuts
-   [x] Terminal search
-   [x] Native clipboard support
-   [x] OSC 133 shell integration
-   [x] Production Linux packages
-   [x] macOS support

### Planned

-   [ ] Windows support
-   [ ] Persistent settings
-   [ ] Persistent command history
-   [ ] Improved shell integration
-   [ ] More customization options
-   [ ] Additional workflow-focused features

------------------------------------------------------------------------

## 🤝 Contributing

Glyph is an open-source project and contributions are welcome.

If you find a bug or have an idea:

1.  Check the existing issues.
2.  Open a new issue if it has not already been reported.
3.  For code changes, create a focused pull request.
4.  Explain what changed and why.

Before contributing, please read the project's contribution guidelines
when available.

------------------------------------------------------------------------

## 🐛 Feedback

Found a bug?

**[Open an issue](../../issues/new)**

Have an idea?

**[Request a feature](../../issues/new)**

Feedback is especially valuable while Glyph is still evolving.

------------------------------------------------------------------------

## 📄 License

Glyph is released under the **MIT License**.

See [LICENSE](LICENSE) for the complete license text.

------------------------------------------------------------------------

## ☕ Support Glyph

Glyph is free and open source.

If you find it useful and want to support development, you can support the project on Buy Me a Coffee.

<a href="https://buymeacoffee.com/sarathkumar">
  <img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" width="180" alt="Buy Me A Coffee">
</a>


**Happy Glyping. 🖤**


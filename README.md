# mp3w

A Rust CLI tool that cleans YouTube URLs (removing radio/playlist parameters), fetches video metadata, downloads audio as MP3 with embedded cover art, and saves files using sanitized video titles.

> [!IMPORTANT]
> `yt-dlp` and `ffmpeg` must be installed and available in your `PATH`.

## Prerequisites & Dependencies

`mp3w` requires two external command-line tools to be available in your `PATH` (or in a local `libs/` folder during development):

- **`yt-dlp`** — fetches metadata and downloads audio streams.
- **`ffmpeg`** — transcodes audio to MP3 and embeds thumbnails.
- **Rust toolchain** (`cargo` and `rustc`) — *only needed if you choose to build from source.*

By default, downloaded files are written to `~/Music/mp3w` (on Windows, verify/adjust your output directory logic if `HOME` is not set).

## Installation

### Option 1: Prebuilt Installer (Recommended)

Install the latest release automatically using the `cargo-dist` installer scripts (this also enables built-in update notifications via `axoupdater`):

#### macOS / Linux

1. Install `yt-dlp` and `ffmpeg`:
   - **macOS (Homebrew):** `brew install yt-dlp ffmpeg`
   - **Ubuntu/Debian:** `sudo apt update && sudo apt install -y ffmpeg yt-dlp`
   - **Arch Linux:** `sudo pacman -S yt-dlp ffmpeg`
   - **Fedora:** `sudo dnf install yt-dlp ffmpeg`

2. Install `mp3w`:
   ```bash
   curl --proto '=https' --tlsv1.2 -LsSf https://github.com/Chris2010l/mp3w/releases/latest/download/mp3w-installer.sh | sh
   ```

#### Windows (PowerShell)

1. Install `yt-dlp` and `ffmpeg`:
   ```powershell
   winget install yt-dlp.yt-dlp Gyan.FFmpeg
   ```

2. Restart your terminal so `PATH` updates are picked up, then install `mp3w`:
   ```powershell
   powershell -ExecutionPolicy Bypass -c "irm https://github.com/Chris2010l/mp3w/releases/latest/download/mp3w-installer.ps1 | iex"
   ```

---

### Option 2: Manual Binary Download

Alternatively, download the prebuilt archive (`mp3w-<target>.tar.gz` or `.zip`) directly from the [GitHub Releases](https://github.com/Chris2010l/mp3w/releases) page, extract the binary, and place it in a directory included in your `PATH` (e.g., `/usr/local/bin`, `~/.local/bin`, or `C:\Tools\mp3w`).

---

### Option 3: Install from Source with Cargo

1. Install Rust via [rustup.rs](https://rustup.rs/) if you do not have it yet.
2. Clone the repository and install globally:
   ```bash
   git clone https://github.com/Chris2010l/mp3w.git
   cd mp3w
   cargo install --path .
   ```
3. Make sure Cargo's binary directory is in your `PATH`:
   - macOS / Linux: `$HOME/.cargo/bin`
   - Windows (PowerShell): `%USERPROFILE%\.cargo\bin`

## Usage

Show available commands and options:

```bash
mp3w --help
```

Clean a YouTube URL without downloading:

```bash
mp3w clean "https://www.youtube.com/watch?v=2igups6VdcA&list=RD2igups6VdcA&start_radio=1"
```

Download a video as an MP3 with embedded cover art:

```bash
mp3w download "https://www.youtube.com/watch?v=2igups6VdcA&list=RD2igups6VdcA&start_radio=1"
```

## Building a Release Locally

```bash
cargo test
cargo build --release
```

The optimized binary will be at `target/release/mp3w` (or `target\release\mp3w.exe` on Windows).

## Troubleshooting

- **`yt-dlp` or `ffmpeg` not found:** Confirm both binaries work directly in a new terminal session (`which yt-dlp ffmpeg` on macOS/Linux, `where.exe yt-dlp ffmpeg` on Windows).
- **Command not found after installation:** Ensure `~/.local/bin` (or `$HOME/.cargo/bin`) is in your `PATH` and reopen your shell.
- **Outdated extractor errors:** Update `yt-dlp` regularly (`brew upgrade yt-dlp`, `yt-dlp -U`, or via your system's package manager).

## License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.

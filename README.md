# mp3w

A Rust CLI tool that cleans YouTube URLs (removing radio/playlist parameters), fetches video metadata, downloads audio as MP3 with embedded cover art, and saves files using sanitized video titles.

> [!WARNING]
> Urgent info that needs immediate user attention to avoid problems (e.g., `yt-dlp` and `ffmpeg` must be installed in your `PATH`).
> And you need to complile it from source because the other methods are still in development!

## Prerequisites & Dependencies

`mp3w` requires two external command-line tools to be available in your `PATH` (or in a local `libs/` folder during development):

- **Rust toolchain** (`cargo` and `rustc`) — only needed when building from source or installing via Cargo.
- **`yt-dlp`** — fetches metadata and downloads audio streams.
- **`ffmpeg`** — transcodes audio to MP3 and embeds thumbnails.

By default, downloaded files are written to `~/Music/mp3w` (on Windows, verify/adjust your output directory logic if `HOME` is not set).

## Installation

### Option 1: Install from Source with Cargo (Recommended for Rust users)

1. Install Rust via https://rustup.rs/ if you do not have it yet.
2. Clone the repository and install globally:

   ```bash
   git clone https://github.com/Chris2010l/mp3w.git
   cd mp3w
   cargo install --path .
   ```

3. Make sure Cargo's binary directory is in your `PATH`:
   - macOS / Linux: `$HOME/.cargo/bin`
   - Windows (PowerShell): `%USERPROFILE%\.cargo\bin`

---

### Option 2: Platform Setup + Prebuilt Release Binary

#### macOS

1. Install Homebrew (if not already installed), then install the external dependencies:

   ```bash
   brew install yt-dlp ffmpeg
   ```

2. Download the macOS release archive (`mp3w-<version>-<arch>.tar.gz`), extract it, and move the binary into your `PATH`:

   ```bash
   tar -xzf mp3w-*.tar.gz
   sudo mv mp3w /usr/local/bin/
   ```

3. Verify:

   ```bash
   mp3w --help
   yt-dlp --version
   ffmpeg -version
   ```

#### Linux

1. Install `yt-dlp` and `ffmpeg` using your distribution's package manager (example for Debian/Ubuntu; `yt-dlp` can also be installed via `pipx` or official binaries if your distro package is outdated):

   ```bash
   sudo apt update
   sudo apt install -y ffmpeg yt-dlp
   ```

   (Arch Linux: `sudo pacman -S yt-dlp ffmpeg` | Fedora: `sudo dnf install yt-dlp ffmpeg`)

2. Extract the Linux release archive and install into `~/.local/bin` or `/usr/local/bin`:

   ```bash
   tar -xzf mp3w-*.tar.gz
   mkdir -p ~/.local/bin
   mv mp3w ~/.local/bin/
   ```

   Ensure `~/.local/bin` is in your `PATH` (for example in `~/.bashrc` or `~/.zshrc`):

   ```bash
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. Verify:

   ```bash
   mp3w --help
   ```

#### Windows

1. Install `yt-dlp` and `ffmpeg` using `winget` (or Scoop/Chocolatey):

   ```powershell
   winget install yt-dlp.yt-dlp Gyan.FFmpeg
   ```

2. Restart your terminal so `PATH` updates are picked up.
3. Extract the Windows release archive (`mp3w.exe`) into a folder such as `C:\Tools\mp3w` and add `C:\Tools\mp3w` to your User or System Environment Variables -> Path.
4. Verify in PowerShell:

   ```powershell
   mp3w.exe --help
   yt-dlp --version
   ffmpeg -version
   ```

## Usage

Show available commands and options:

```bash
mp3w --help
```

Clean a YouTube URL without downloading:

```bash
mp3w clean "[https://www.youtube.com/watch?v=2igups6VdcA&list=RD2igups6VdcA&start_radio=1](https://www.youtube.com/watch?v=2igups6VdcA&list=RD2igups6VdcA&start_radio=1)"
```

Download a video as an MP3 with embedded cover art:

```bash
mp3w download "[https://www.youtube.com/watch?v=2igups6VdcA&list=RD2igups6VdcA&start_radio=1](https://www.youtube.com/watch?v=2igups6VdcA&list=RD2igups6VdcA&start_radio=1)"
```

## Building a Release Locally

```bash
cargo test
cargo build --release
```

The optimized binary will be at `target/release/mp3w` (or `target\release\mp3w.exe` on Windows).

## Troubleshooting

- `yt-dlp` or `ffmpeg` not found: Confirm both binaries work directly in a new terminal session (`which yt-dlp ffmpeg` on macOS/Linux, `where.exe yt-dlp ffmpeg` on Windows).
- Command not found after `cargo install`: Add the Cargo `bin` folder to your `PATH` and reopen your shell.
- Outdated extractor errors: Update `yt-dlp` regularly (`brew upgrade yt-dlp`, `yt-dlp -U` if supported by your install method, or your package manager).

## License

Add your chosen license here (for example, MIT or Apache-2.0) and include a `LICENSE` file in the repository.

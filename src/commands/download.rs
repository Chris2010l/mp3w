use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use yt_dlp::Downloader;
use yt_dlp::client::deps::Libraries;
use yt_dlp::model::selector::AudioQuality;

use crate::logger::{log_fatal, log_info, log_verbose};

struct ProgressBar {
    width: usize,
    last_step: Option<usize>,
    max_progress: f64,
    finished: bool,
}

impl ProgressBar {
    pub fn new(width: usize) -> Self {
        Self {
            width: width.max(6),
            last_step: None,
            max_progress: 0.0,
            finished: false,
        }
    }

    fn render(&mut self, progress: f64) {
        if self.finished {
            return;
        }

        let clamped = progress.clamp(0.0, 1.0).max(self.max_progress);
        self.max_progress = clamped;

        let percent = clamped * 100.0;
        let step = ((clamped * self.width as f64).round() as usize).min(self.width);

        if self.last_step == Some(step) && clamped < 1.0 {
            return;
        }
        self.last_step = Some(step);

        let empty = self.width - step;
        let bar = format!("{}{}", "-".repeat(step), " ".repeat(empty));

        let mut stderr = io::stderr().lock();
        let _ = write!(stderr, "\r[{bar}] {percent:5.1}%");

        if clamped >= 1.0 {
            self.finished = true;
            let _ = writeln!(stderr);
        }
        let _ = stderr.flush();
    }
}

// Clean the YouTube URL
fn clean_yt_url(raw: String) -> String {
    if let Some((base, _)) = raw.split_once("&list=") {
        log_verbose(&format!("Stripped playlist query from URL: {base}"));
        base.to_string()
    } else {
        raw
    }
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            other => other,
        })
        .collect();

    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "audio".to_string()
    } else {
        trimmed.chars().take(120).collect()
    }
}

fn find_in_path(binary: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(binary);
        if candidate.is_file() {
            return Some(candidate);
        }
        #[cfg(windows)]
        {
            let exe = dir.join(format!("{binary}.exe"));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

fn resolve_tool(local_name: &str, system_name: &str) -> PathBuf {
    let local = Path::new("libs").join(local_name);
    if local.exists() {
        log_verbose(&format!(
            "Using local {system_name} binary: {}",
            local.display()
        ));
        return local;
    }
    let resolved = find_in_path(system_name).unwrap_or_else(|| {
        log_fatal(&format!(
            "'{system_name}' wasn't found in libs/ or in PATH."
        ))
    });
    log_verbose(&format!(
        "Using system {system_name} binary: {}",
        resolved.display()
    ));
    resolved
}

pub async fn download(link: String) -> Result<(), Box<dyn std::error::Error>> {
    log_verbose(&format!("Input URL: {link}"));
    let url = clean_yt_url(link);
    let youtube = resolve_tool("yt-dlp", "yt-dlp");
    let ffmpeg = resolve_tool("ffmpeg", "ffmpeg");

    log_info("Building...");
    let libraries = Libraries::new(youtube, ffmpeg);
    let output_dir = crate::storage::get_output_dir()
        .unwrap_or_else(|_| log_fatal("Couldn't resolve output directory"));
    log_verbose(&format!(
        "Ensuring download output directory exists: {}",
        output_dir.display()
    ));
    tokio::fs::create_dir_all(&output_dir).await?;
    let downloader = Downloader::builder(libraries, output_dir).build().await?;
    let bar = Arc::new(Mutex::new(ProgressBar::new(32)));
    let bar_cb = Arc::clone(&bar);

    log_info("Fetching Infos...");
    let video = downloader.fetch_video_infos(url).await?;
    log_verbose(&format!("Fetched video title: '{}'", video.title));
    let title = sanitize_filename(&video.title);
    let output_file = format!("{title}.mp3");
    log_verbose(&format!("Sanitized output filename: {output_file}"));

    // Audio extensions (.mp3, .m4a, .aac, .opus, .ogg, .flac, .wav) automatically
    // trigger audio-only mode, only download the audio stream, transcode if necessary
    // (e.g. to MP3 via FFmpeg libmp3lame), report accurate monotonic progress,
    // and embed the video thumbnail directly into the output file's metadata.
    log_info("Downloading...");
    log_verbose("Starting download with audio_quality=Best, embed_thumbnail=true");
    let result = downloader
        .download(&video, &output_file)
        .audio_quality(AudioQuality::Best)
        .embed_thumbnail(true)
        .with_progress(move |progress| {
            if let Ok(mut guard) = bar_cb.lock() {
                guard.render(progress);
            }
        })
        .execute()
        .await;

    let audio_path = match result {
        Ok(path) => path,
        Err(err) => {
            eprintln!();
            return Err(err.into());
        }
    };

    log_verbose(&format!(
        "Audio saved with embedded cover to => {}",
        audio_path.display()
    ));
    Ok(())
}

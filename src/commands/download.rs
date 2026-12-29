use std::path::{Path, PathBuf};
use yt_dlp::Downloader;
use yt_dlp::client::deps::Libraries;
use yt_dlp::model::selector::AudioQuality;

// Clean the YouTubeURl
fn clean_yt_url(raw: String) -> String {
    if let Some((base, _)) = raw.split_once("&list=") {
        base.to_string()
    } else {
        raw.to_string()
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

fn resolve_tool(local_name: &str, system_name: &str) -> Result<PathBuf, String> {
    let local = Path::new("libs").join(local_name);
    if local.exists() {
        return Ok(local);
    }
    find_in_path(system_name)
        .ok_or_else(|| format!("'{system_name}' didnt find in libs/ nor in PATH."))
}

pub async fn download(mut link: String) -> Result<(), Box<dyn std::error::Error>> {
    link = clean_yt_url(link);
    let youtube = resolve_tool("yt-dlp", "yt-dlp")?;
    let ffmpeg = resolve_tool("ffmpeg", "ffmpeg")?;

    println!("Building...");
    let libraries = Libraries::new(youtube, ffmpeg);
    let output_dir = crate::storage::get_output_dir().unwrap();
    tokio::fs::create_dir_all(&output_dir).await?;
    let downloader = Downloader::builder(libraries, output_dir).build().await?;

    println!("Fetching Infos...");
    let url = link;
    let video = downloader.fetch_video_infos(url).await?;
    let title = sanitize_filename(&video.title);
    let output_file = format!("{title}.mp3");

    // Audio extensions (.mp3, .m4a, .aac, .opus, .ogg, .flac, .wav) automatically
    // trigger audio-only mode, only download the audio stream, transcode if necessary
    // (e.g. to MP3 via FFmpeg libmp3lame), report accurate monotonic progress,
    // and embed the video thumbnail directly into the output file's metadata.
    println!("Downloading...");
    let audio_path = downloader
        .download(&video, &output_file)
        .audio_quality(AudioQuality::Best)
        .embed_thumbnail(true)
        .with_progress(|progress| {
            println!("Download progress => {:.1}%", progress * 100.0);
        })
        .execute()
        .await?;

    println!("Audio saved with embedded cover to => {:?}", audio_path);
    Ok(())
}

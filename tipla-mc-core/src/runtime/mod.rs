use std::{
    env,
    fs::File,
    io::{BufReader, Write, stdout},
    process::Command,
};

use flate2::bufread::GzDecoder;
use reqwest::header::{CONTENT_DISPOSITION, CONTENT_LENGTH};
use tokio::fs::{create_dir_all, read_dir, remove_dir_all, remove_file, rename};

use crate::paths::app_paths::AppPaths;

pub mod paper;

pub trait ServerRuntime {
    fn install_java(version: u32) -> impl std::future::Future<Output = anyhow::Result<()>> + Send {
        async move {
            let data_path = AppPaths::new().data;
            let java_dir_path = data_path.join("java");
            create_dir_all(&java_dir_path).await?;
            let mut response = reqwest::get(format!(
                "https://api.adoptium.net/v3/binary/latest/{version}/ga/{}/{}/jdk/hotspot/normal/eclipse",
                env::consts::OS,
                env::consts::ARCH
            ))
            .await?;
            let headers = response.headers();
            let default_name = if cfg!(windows) {
                "java.zip"
            } else {
                "java.tar.gz"
            };
            let file_name = headers[CONTENT_DISPOSITION]
                .to_str()?
                .split_once("filename=")
                .map(|(_, next)| {
                    next.split(";")
                        .next()
                        .unwrap_or(next)
                        .trim()
                        .trim_matches('"')
                })
                .unwrap_or(default_name);
            let java_compressed_path = &java_dir_path.join(file_name);
            let mut file = File::create(java_compressed_path)?;
            let content_length = headers[CONTENT_LENGTH].to_str()?.parse::<f64>()?;
            let total_mb = content_length / (1024.0 * 1024.0);
            let mut partial_mb: f64 = 0.0;
            while let Some(chunk) = response.chunk().await? {
                let progress = ((partial_mb / total_mb) * 50.0).min(50.0) as usize;
                partial_mb += chunk.len() as f64 / (1024.0 * 1024.0);
                file.write_all(&chunk)?;
                print!(
                    "\rPROGRESS: [{}{}] {partial_mb:.2} / {total_mb:.2} MB",
                    "+".repeat(progress),
                    "-".repeat(50 - progress)
                );
                stdout().flush()?;
            }
            println!();
            println!("Extracting....");
            let java_compressed_file = File::open(java_compressed_path)?;
            let extension = java_compressed_path
                .extension()
                .map(|ext| ext.to_str().unwrap_or(""));
            match extension {
                Some("gz") => {
                    let decoder = GzDecoder::new(BufReader::new(java_compressed_file));
                    tar::Archive::new(decoder).unpack(&java_dir_path)?;
                }
                Some("zip") => {
                    let mut zip = zip::ZipArchive::new(java_compressed_file)?;
                    zip.extract(&java_dir_path)?;
                }
                _ => {}
            }
            if java_dir_path.join(format!("java{version}")).exists() {
                remove_dir_all(&java_dir_path.join(format!("java{version}"))).await?;
            }
            let mut entries = read_dir(&java_dir_path).await?;
            while let Some(entry) = entries.next_entry().await? {
                if entry.path().is_dir() && entry.file_name().to_string_lossy().starts_with("jdk") {
                    rename(&entry.path(), &java_dir_path.join(format!("java{version}"))).await?;
                }
            }
            remove_file(&java_compressed_path).await?;
            println!("SUCCESS!!!");
            println!(
                "Java downloaded at {}",
                java_dir_path.to_str().unwrap_or("")
            );
            Ok(())
        }
    }
    fn check_java() -> bool {
        Command::new("java")
            .arg("--version")
            .output()
            .is_ok_and(|out| out.status.success())
    }
    fn install_paper() -> impl std::future::Future<Output = anyhow::Result<()>> + Send;
}

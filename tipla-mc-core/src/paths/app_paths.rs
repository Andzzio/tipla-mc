use std::path::PathBuf;

use directories::ProjectDirs;

pub struct AppPaths {
    pub config: PathBuf,
    pub data: PathBuf,
}
impl AppPaths {
    pub fn new() -> Self {
        let Some(proj_dirs) = ProjectDirs::from("com", "Andzzio", "Tipla MC") else {
            return Self {
                config: PathBuf::from(""),
                data: PathBuf::from(""),
            };
        };
        Self {
            config: proj_dirs.config_local_dir().to_path_buf(),
            data: proj_dirs.config_local_dir().to_path_buf(),
        }
    }
}

impl Default for AppPaths {
    fn default() -> Self {
        Self::new()
    }
}

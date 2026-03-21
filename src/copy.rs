use std::error::Error;
use std::path::{Path, PathBuf};
use std::fs;
use std::fmt::{Debug, Display};
use super::params::{POSTS_TEMP_DIR, POSTS_DIR};

const TEMPLATE_NAMES: [&'static str; 3] = [
    "index.html",
    "styles.css",
    "main.js",
];

const TEMPLATES: [&'static str; 3] = [
    include_str!("../templates/index.html"),
    include_str!("../templates/styles.css"),
    include_str!("../templates/main.js"),
];

const ASSETS_DIR: &'static str = "assets";

#[derive(Debug)]
#[allow(unused)]
struct CopyError(PathBuf);

impl Display for CopyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl Error for CopyError {}

#[derive(Debug)]
#[allow(unused)]
struct CleanError(PathBuf);

impl Display for CleanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl Error for CleanError {}

pub fn clean_dir(target_dir: &str) -> Result<(), Box<dyn Error>> {
    if fs::exists(&target_dir)? {
        fs::remove_dir_all(&target_dir)
            .map_err(|_| CleanError(PathBuf::from(target_dir)))?;
    }

    fs::create_dir(target_dir)
        .map_err(|_| CleanError(PathBuf::from(target_dir)))?;

    Ok(())
}

pub fn copy_assets(target_dir: &str) -> Result<(), Box<dyn Error>> {
    let source_assets_path = PathBuf::from(ASSETS_DIR);
    let target_assets_path = PathBuf::from(target_dir).join(ASSETS_DIR);

    copy_dir_recursive(&source_assets_path, &target_assets_path)?;

    Ok(())
}

pub fn move_posts(target_dir: &str) -> Result<(), Box<dyn Error>> {
    let source_posts_path = PathBuf::from(POSTS_TEMP_DIR);
    let target_posts_path = PathBuf::from(target_dir).join(POSTS_DIR);

    copy_dir_recursive(&source_posts_path, &target_posts_path)?;

    fs::remove_dir_all(&source_posts_path)
        .map_err(|_| CleanError(target_posts_path))?;

    Ok(())
}

pub fn copy_templates(target_dir: &str) -> Result<(), Box<dyn Error>> {
    for num in 0..TEMPLATES.len() {
        let target_template_path = PathBuf::from(target_dir).join(TEMPLATE_NAMES[num]);
        fs::write(&target_template_path, TEMPLATES[num])
            .map_err(|_| CopyError(PathBuf::from(TEMPLATE_NAMES[num])))?;
    }

    Ok(())
}

fn copy_dir_recursive(source_dir: &Path, target_dir: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir(target_dir)
        .map_err(|_| CopyError(target_dir.to_path_buf()))?;

    for entry in fs::read_dir(source_dir)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let file_name  = entry.file_name();

        let source_file_path = source_dir.join(&file_name);
        let target_file_path = target_dir.join(&file_name);

        if file_type.is_file() {
            fs::copy(&source_file_path, &target_file_path)
                .map_err(|_| CopyError(source_file_path))?;
        } else if file_type.is_dir() {
            copy_dir_recursive(&source_file_path, &target_file_path)?;
        }
    }
    
    Ok(())
}

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileItem {
    pub name: String,
    pub path: String,
    pub is_directory: bool,
    pub size: u64,
    pub modified: String,
    pub file_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinderState {
    pub current_path: String,
    pub items: Vec<FileItem>,
    pub selected_items: Vec<String>,
    pub view_mode: ViewMode,
    pub search_query: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ViewMode {
    List,
    Grid,
    Icons,
}

impl Default for FinderState {
    fn default() -> Self {
        Self {
            current_path: std::env::current_dir().unwrap_or_default().to_string_lossy().to_string(),
            items: Vec::new(),
            selected_items: Vec::new(),
            view_mode: ViewMode::List,
            search_query: String::new(),
        }
    }
}

pub struct Finder {
    state: FinderState,
}

impl Finder {
    pub fn new() -> Self {
        Self {
            state: FinderState::default(),
        }
    }

    pub fn navigate_to(&mut self, path: &str) -> Result<()> {
        let path_buf = PathBuf::from(path);
        if !path_buf.exists() {
            return Err(anyhow::anyhow!("Path does not exist"));
        }

        self.state.current_path = path.to_string();
        self.refresh_items()?;
        Ok(())
    }

    pub fn refresh_items(&mut self) -> Result<()> {
        let path = PathBuf::from(&self.state.current_path);
        let mut items = Vec::new();

        if let Ok(entries) = fs::read_dir(&path) {
            for entry in entries.flatten() {
                if let Ok(metadata) = entry.metadata() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let path = entry.path().to_string_lossy().to_string();
                    let is_directory = metadata.is_dir();
                    let size = metadata.len();
                    let modified = metadata.modified()
                        .map(|time| format!("{:?}", time))
                        .unwrap_or_else(|_| "Unknown".to_string());
                    
                    let file_type = if is_directory {
                        "Directory".to_string()
                    } else {
                        entry.path().extension()
                            .map(|ext| ext.to_string_lossy().to_uppercase())
                            .unwrap_or_else(|| "File".to_string())
                    };

                    items.push(FileItem {
                        name,
                        path,
                        is_directory,
                        size,
                        modified,
                        file_type,
                    });
                }
            }
        }

        items.sort_by(|a, b| {
            if a.is_directory && !b.is_directory {
                std::cmp::Ordering::Less
            } else if !a.is_directory && b.is_directory {
                std::cmp::Ordering::Greater
            } else {
                a.name.to_lowercase().cmp(&b.name.to_lowercase())
            }
        });

        self.state.items = items;
        Ok(())
    }

    pub fn search(&mut self, query: &str) -> Result<Vec<FileItem>> {
        self.state.search_query = query.to_string();
        
        let results: Vec<FileItem> = self.state.items
            .iter()
            .filter(|item| {
                item.name.to_lowercase().contains(&query.to_lowercase()) ||
                item.file_type.to_lowercase().contains(&query.to_lowercase())
            })
            .cloned()
            .collect();

        Ok(results)
    }

    pub fn get_state(&self) -> &FinderState {
        &self.state
    }

    pub fn go_back(&mut self) -> Result<()> {
        let current_path = PathBuf::from(&self.state.current_path);
        if let Some(parent) = current_path.parent() {
            self.navigate_to(&parent.to_string_lossy())?;
        }
        Ok(())
    }

    pub fn create_folder(&mut self, name: &str) -> Result<()> {
        let new_path = PathBuf::from(&self.state.current_path).join(name);
        fs::create_dir(&new_path)?;
        self.refresh_items()?;
        Ok(())
    }

    pub fn delete_item(&mut self, path: &str) -> Result<()> {
        let item_path = PathBuf::from(path);
        if item_path.is_dir() {
            fs::remove_dir_all(&item_path)?;
        } else {
            fs::remove_file(&item_path)?;
        }
        self.refresh_items()?;
        Ok(())
    }
}
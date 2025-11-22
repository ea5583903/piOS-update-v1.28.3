use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use anyhow::Result;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSystemManager {
    pub virtual_drives: HashMap<String, VirtualDrive>,
    pub recent_files: Vec<FileReference>,
    pub bookmarks: Vec<Bookmark>,
    pub trash: Vec<TrashItem>,
    pub sync_settings: SyncSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VirtualDrive {
    pub id: String,
    pub name: String,
    pub mount_point: String,
    pub drive_type: DriveType,
    pub total_space: u64,
    pub used_space: u64,
    pub available_space: u64,
    pub file_system: String,
    pub permissions: DrivePermissions,
    pub encryption_enabled: bool,
    pub is_mounted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DriveType {
    Local,
    Network,
    Cloud,
    Removable,
    Virtual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrivePermissions {
    pub read: bool,
    pub write: bool,
    pub execute: bool,
    pub delete: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileReference {
    pub id: String,
    pub name: String,
    pub path: String,
    pub file_type: FileType,
    pub size: u64,
    pub created: DateTime<Utc>,
    pub modified: DateTime<Utc>,
    pub accessed: DateTime<Utc>,
    pub permissions: FilePermissions,
    pub metadata: FileMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FileType {
    Document,
    Spreadsheet,
    Presentation,
    Image,
    Video,
    Audio,
    Archive,
    Executable,
    Text,
    Directory,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilePermissions {
    pub owner: PermissionSet,
    pub group: PermissionSet,
    pub others: PermissionSet,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionSet {
    pub read: bool,
    pub write: bool,
    pub execute: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {
    pub owner: String,
    pub group: String,
    pub tags: Vec<String>,
    pub description: Option<String>,
    pub checksum: Option<String>,
    pub version: Option<String>,
    pub backup_count: u32,
    pub locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub name: String,
    pub path: String,
    pub icon: Option<String>,
    pub created: DateTime<Utc>,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrashItem {
    pub id: String,
    pub original_path: String,
    pub original_name: String,
    pub deleted_date: DateTime<Utc>,
    pub size: u64,
    pub file_type: FileType,
    pub can_restore: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncSettings {
    pub enabled: bool,
    pub cloud_provider: Option<CloudProvider>,
    pub sync_frequency: SyncFrequency,
    pub conflict_resolution: ConflictResolution,
    pub excluded_patterns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CloudProvider {
    OneDrive,
    GoogleDrive,
    Dropbox,
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SyncFrequency {
    RealTime,
    Every5Minutes,
    Every15Minutes,
    Every30Minutes,
    Hourly,
    Daily,
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictResolution {
    KeepBoth,
    KeepNewest,
    KeepLocal,
    KeepRemote,
    AskUser,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    pub term: String,
    pub file_types: Vec<FileType>,
    pub size_range: Option<(u64, u64)>,
    pub date_range: Option<(DateTime<Utc>, DateTime<Utc>)>,
    pub location: Option<String>,
    pub include_content: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub files: Vec<FileReference>,
    pub total_count: usize,
    pub search_time_ms: u64,
    pub suggestions: Vec<String>,
}

impl FileSystemManager {
    pub fn new() -> Self {
        let mut manager = Self {
            virtual_drives: HashMap::new(),
            recent_files: Vec::new(),
            bookmarks: Vec::new(),
            trash: Vec::new(),
            sync_settings: SyncSettings::default(),
        };

        manager.initialize_default_drives();
        manager.create_default_bookmarks();
        manager
    }

    fn initialize_default_drives(&mut self) {
        let system_drive = VirtualDrive {
            id: "system".to_string(),
            name: "System".to_string(),
            mount_point: "/".to_string(),
            drive_type: DriveType::Local,
            total_space: 1024 * 1024 * 1024 * 256, // 256 GB
            used_space: 1024 * 1024 * 1024 * 128,   // 128 GB used
            available_space: 1024 * 1024 * 1024 * 128, // 128 GB available
            file_system: "ext4".to_string(),
            permissions: DrivePermissions {
                read: true,
                write: true,
                execute: true,
                delete: true,
            },
            encryption_enabled: true,
            is_mounted: true,
        };

        let documents_drive = VirtualDrive {
            id: "documents".to_string(),
            name: "Documents".to_string(),
            mount_point: "/home/user/Documents".to_string(),
            drive_type: DriveType::Virtual,
            total_space: 1024 * 1024 * 1024 * 100, // 100 GB
            used_space: 1024 * 1024 * 1024 * 25,   // 25 GB used
            available_space: 1024 * 1024 * 1024 * 75, // 75 GB available
            file_system: "virtual".to_string(),
            permissions: DrivePermissions {
                read: true,
                write: true,
                execute: false,
                delete: true,
            },
            encryption_enabled: true,
            is_mounted: true,
        };

        self.virtual_drives.insert("system".to_string(), system_drive);
        self.virtual_drives.insert("documents".to_string(), documents_drive);
    }

    fn create_default_bookmarks(&mut self) {
        let bookmarks = vec![
            Bookmark {
                id: Uuid::new_v4().to_string(),
                name: "Desktop".to_string(),
                path: "/home/user/Desktop".to_string(),
                icon: Some("desktop".to_string()),
                created: Utc::now(),
                category: "Quick Access".to_string(),
            },
            Bookmark {
                id: Uuid::new_v4().to_string(),
                name: "Documents".to_string(),
                path: "/home/user/Documents".to_string(),
                icon: Some("folder-documents".to_string()),
                created: Utc::now(),
                category: "Quick Access".to_string(),
            },
            Bookmark {
                id: Uuid::new_v4().to_string(),
                name: "Downloads".to_string(),
                path: "/home/user/Downloads".to_string(),
                icon: Some("folder-download".to_string()),
                created: Utc::now(),
                category: "Quick Access".to_string(),
            },
        ];

        self.bookmarks = bookmarks;
    }

    pub fn create_file(&mut self, path: &str, content: &[u8]) -> Result<String> {
        let file_id = Uuid::new_v4().to_string();
        let path_buf = PathBuf::from(path);
        
        let file_ref = FileReference {
            id: file_id.clone(),
            name: path_buf.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            path: path.to_string(),
            file_type: Self::determine_file_type(&path_buf),
            size: content.len() as u64,
            created: Utc::now(),
            modified: Utc::now(),
            accessed: Utc::now(),
            permissions: FilePermissions::default(),
            metadata: FileMetadata {
                owner: "user".to_string(),
                group: "users".to_string(),
                tags: Vec::new(),
                description: None,
                checksum: Some(Self::calculate_checksum(content)),
                version: Some("1.0".to_string()),
                backup_count: 0,
                locked: false,
            },
        };

        std::fs::write(path, content)?;
        self.add_to_recent_files(file_ref);

        Ok(file_id)
    }

    pub fn delete_file(&mut self, path: &str) -> Result<()> {
        let path_buf = PathBuf::from(path);
        
        if path_buf.exists() {
            let metadata = std::fs::metadata(&path_buf)?;
            
            let trash_item = TrashItem {
                id: Uuid::new_v4().to_string(),
                original_path: path.to_string(),
                original_name: path_buf.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string(),
                deleted_date: Utc::now(),
                size: metadata.len(),
                file_type: Self::determine_file_type(&path_buf),
                can_restore: true,
            };

            if path_buf.is_dir() {
                std::fs::remove_dir_all(&path_buf)?;
            } else {
                std::fs::remove_file(&path_buf)?;
            }

            self.trash.push(trash_item);
        }

        Ok(())
    }

    pub fn restore_from_trash(&mut self, trash_id: &str) -> Result<()> {
        if let Some(pos) = self.trash.iter().position(|item| item.id == trash_id) {
            let trash_item = self.trash.remove(pos);
            
            if trash_item.can_restore {
                std::fs::File::create(&trash_item.original_path)?;
            }
        }

        Ok(())
    }

    pub fn empty_trash(&mut self) -> Result<()> {
        self.trash.clear();
        Ok(())
    }

    pub fn copy_file(&mut self, source: &str, destination: &str) -> Result<()> {
        std::fs::copy(source, destination)?;
        
        if let Ok(content) = std::fs::read(destination) {
            self.create_file(destination, &content)?;
        }

        Ok(())
    }

    pub fn move_file(&mut self, source: &str, destination: &str) -> Result<()> {
        std::fs::rename(source, destination)?;
        
        self.recent_files.retain(|file| file.path != source);
        
        if let Ok(content) = std::fs::read(destination) {
            self.create_file(destination, &content)?;
        }

        Ok(())
    }

    pub fn search_files(&self, query: SearchQuery) -> Result<SearchResult> {
        let start_time = std::time::Instant::now();
        let mut results = Vec::new();

        for file_ref in &self.recent_files {
            let matches_term = if query.term.is_empty() {
                true
            } else {
                file_ref.name.to_lowercase().contains(&query.term.to_lowercase()) ||
                file_ref.path.to_lowercase().contains(&query.term.to_lowercase())
            };

            let matches_type = if query.file_types.is_empty() {
                true
            } else {
                query.file_types.contains(&file_ref.file_type)
            };

            let matches_size = if let Some((min_size, max_size)) = query.size_range {
                file_ref.size >= min_size && file_ref.size <= max_size
            } else {
                true
            };

            let matches_date = if let Some((start_date, end_date)) = query.date_range {
                file_ref.modified >= start_date && file_ref.modified <= end_date
            } else {
                true
            };

            if matches_term && matches_type && matches_size && matches_date {
                results.push(file_ref.clone());
            }
        }

        let search_time = start_time.elapsed().as_millis() as u64;

        Ok(SearchResult {
            total_count: results.len(),
            files: results,
            search_time_ms: search_time,
            suggestions: Vec::new(),
        })
    }

    pub fn create_bookmark(&mut self, name: &str, path: &str, category: &str) -> Result<String> {
        let bookmark = Bookmark {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            path: path.to_string(),
            icon: None,
            created: Utc::now(),
            category: category.to_string(),
        };

        let bookmark_id = bookmark.id.clone();
        self.bookmarks.push(bookmark);

        Ok(bookmark_id)
    }

    pub fn remove_bookmark(&mut self, bookmark_id: &str) -> Result<()> {
        self.bookmarks.retain(|bookmark| bookmark.id != bookmark_id);
        Ok(())
    }

    pub fn get_drive_info(&self, drive_id: &str) -> Option<&VirtualDrive> {
        self.virtual_drives.get(drive_id)
    }

    pub fn mount_drive(&mut self, drive_id: &str) -> Result<()> {
        if let Some(drive) = self.virtual_drives.get_mut(drive_id) {
            drive.is_mounted = true;
        }
        Ok(())
    }

    pub fn unmount_drive(&mut self, drive_id: &str) -> Result<()> {
        if let Some(drive) = self.virtual_drives.get_mut(drive_id) {
            drive.is_mounted = false;
        }
        Ok(())
    }

    pub fn get_recent_files(&self) -> &Vec<FileReference> {
        &self.recent_files
    }

    pub fn get_bookmarks(&self) -> &Vec<Bookmark> {
        &self.bookmarks
    }

    pub fn get_trash_items(&self) -> &Vec<TrashItem> {
        &self.trash
    }

    fn add_to_recent_files(&mut self, file_ref: FileReference) {
        self.recent_files.retain(|f| f.path != file_ref.path);
        self.recent_files.insert(0, file_ref);
        
        if self.recent_files.len() > 50 {
            self.recent_files.truncate(50);
        }
    }

    fn determine_file_type(path: &Path) -> FileType {
        if path.is_dir() {
            return FileType::Directory;
        }

        if let Some(extension) = path.extension() {
            match extension.to_str().unwrap_or("").to_lowercase().as_str() {
                "doc" | "docx" | "odt" | "rtf" => FileType::Document,
                "xls" | "xlsx" | "ods" | "csv" => FileType::Spreadsheet,
                "ppt" | "pptx" | "odp" => FileType::Presentation,
                "jpg" | "jpeg" | "png" | "gif" | "bmp" | "svg" => FileType::Image,
                "mp4" | "avi" | "mkv" | "mov" | "wmv" => FileType::Video,
                "mp3" | "wav" | "flac" | "aac" | "ogg" => FileType::Audio,
                "zip" | "rar" | "tar" | "gz" | "7z" => FileType::Archive,
                "exe" | "app" | "deb" | "rpm" => FileType::Executable,
                "txt" | "md" | "json" | "xml" | "yaml" => FileType::Text,
                _ => FileType::Unknown,
            }
        } else {
            FileType::Unknown
        }
    }

    fn calculate_checksum(content: &[u8]) -> String {
        format!("sha256:{:x}", content.len())
    }
}

impl Default for SyncSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            cloud_provider: None,
            sync_frequency: SyncFrequency::Manual,
            conflict_resolution: ConflictResolution::AskUser,
            excluded_patterns: vec![
                "*.tmp".to_string(),
                "*.log".to_string(),
                "*.cache".to_string(),
            ],
        }
    }
}

impl Default for FilePermissions {
    fn default() -> Self {
        Self {
            owner: PermissionSet {
                read: true,
                write: true,
                execute: false,
            },
            group: PermissionSet {
                read: true,
                write: false,
                execute: false,
            },
            others: PermissionSet {
                read: false,
                write: false,
                execute: false,
            },
        }
    }
}
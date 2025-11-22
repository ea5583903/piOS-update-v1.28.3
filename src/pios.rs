use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use anyhow::Result;
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub const PIOS_VERSION: &str = "1.35.3";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PiOSSystem {
    pub version: String,
    pub build_number: String,
    pub release_date: DateTime<Utc>,
    pub components: Vec<SystemComponent>,
    pub update_manager: UpdateManager,
    pub kernel_info: KernelInfo,
    pub hardware_info: HardwareInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemComponent {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub status: ComponentStatus,
    pub dependencies: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComponentStatus {
    Running,
    Stopped,
    Failed,
    Updating,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateManager {
    pub available_updates: Vec<SystemUpdate>,
    pub update_history: Vec<UpdateRecord>,
    pub auto_update_enabled: bool,
    pub update_channel: UpdateChannel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemUpdate {
    pub id: String,
    pub version: String,
    pub title: String,
    pub description: String,
    pub size: u64,
    pub release_date: DateTime<Utc>,
    pub security_update: bool,
    pub critical: bool,
    pub components: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRecord {
    pub id: String,
    pub version: String,
    pub installed_date: DateTime<Utc>,
    pub status: UpdateStatus,
    pub rollback_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UpdateStatus {
    Successful,
    Failed,
    RolledBack,
    Pending,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UpdateChannel {
    Stable,
    Beta,
    Development,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KernelInfo {
    pub name: String,
    pub version: String,
    pub architecture: String,
    pub build_date: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareInfo {
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub storage: Vec<StorageDevice>,
    pub network: Vec<NetworkDevice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub model: String,
    pub cores: u32,
    pub threads: u32,
    pub frequency: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total: u64,
    pub available: u64,
    pub speed: u64,
    pub memory_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageDevice {
    pub name: String,
    pub device_type: StorageType,
    pub capacity: u64,
    pub available: u64,
    pub health: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StorageType {
    SSD,
    HDD,
    NVMe,
    EMmc,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkDevice {
    pub name: String,
    pub mac_address: String,
    pub ip_address: Option<String>,
    pub speed: u64,
    pub connected: bool,
}

impl PiOSSystem {
    pub fn new() -> Self {
        Self {
            version: PIOS_VERSION.to_string(),
            build_number: "20241120.1".to_string(),
            release_date: Utc::now(),
            components: Self::initialize_components(),
            update_manager: UpdateManager::new(),
            kernel_info: KernelInfo {
                name: "piKernel".to_string(),
                version: "5.15.0-pi".to_string(),
                architecture: "aarch64".to_string(),
                build_date: Utc::now(),
            },
            hardware_info: Self::detect_hardware(),
        }
    }

    fn initialize_components() -> Vec<SystemComponent> {
        vec![
            SystemComponent {
                id: "core-system".to_string(),
                name: "Core System".to_string(),
                version: PIOS_VERSION.to_string(),
                description: "Core operating system components".to_string(),
                status: ComponentStatus::Running,
                dependencies: vec![],
            },
            SystemComponent {
                id: "file-manager".to_string(),
                name: "File Manager".to_string(),
                version: "2.1.0".to_string(),
                description: "Integrated file management system".to_string(),
                status: ComponentStatus::Running,
                dependencies: vec!["core-system".to_string()],
            },
            SystemComponent {
                id: "system-monitor".to_string(),
                name: "System Monitor".to_string(),
                version: "1.5.2".to_string(),
                description: "Real-time system monitoring".to_string(),
                status: ComponentStatus::Running,
                dependencies: vec!["core-system".to_string()],
            },
            SystemComponent {
                id: "office-suite".to_string(),
                name: "Office Suite".to_string(),
                version: "3.2.1".to_string(),
                description: "Productivity applications suite".to_string(),
                status: ComponentStatus::Running,
                dependencies: vec!["core-system".to_string(), "file-manager".to_string()],
            },
            SystemComponent {
                id: "network-manager".to_string(),
                name: "Network Manager".to_string(),
                version: "1.8.3".to_string(),
                description: "Network configuration and management".to_string(),
                status: ComponentStatus::Running,
                dependencies: vec!["core-system".to_string()],
            },
        ]
    }

    fn detect_hardware() -> HardwareInfo {
        HardwareInfo {
            cpu: CpuInfo {
                model: "ARM Cortex-A72".to_string(),
                cores: 4,
                threads: 4,
                frequency: 1500000000,
            },
            memory: MemoryInfo {
                total: 8589934592,
                available: 4294967296,
                speed: 3200,
                memory_type: "LPDDR4".to_string(),
            },
            storage: vec![
                StorageDevice {
                    name: "Internal Storage".to_string(),
                    device_type: StorageType::EMmc,
                    capacity: 68719476736,
                    available: 34359738368,
                    health: 95,
                }
            ],
            network: vec![
                NetworkDevice {
                    name: "WiFi".to_string(),
                    mac_address: "B8:27:EB:XX:XX:XX".to_string(),
                    ip_address: Some("192.168.1.100".to_string()),
                    speed: 867000000,
                    connected: true,
                },
                NetworkDevice {
                    name: "Ethernet".to_string(),
                    mac_address: "B8:27:EB:YY:YY:YY".to_string(),
                    ip_address: None,
                    speed: 1000000000,
                    connected: false,
                }
            ],
        }
    }

    pub fn check_for_updates(&mut self) -> Result<Vec<SystemUpdate>> {
        let updates = vec![
            SystemUpdate {
                id: Uuid::new_v4().to_string(),
                version: "1.35.4".to_string(),
                title: "Security Update".to_string(),
                description: "Critical security patches and bug fixes".to_string(),
                size: 150000000,
                release_date: Utc::now(),
                security_update: true,
                critical: true,
                components: vec!["core-system".to_string(), "network-manager".to_string()],
            },
            SystemUpdate {
                id: Uuid::new_v4().to_string(),
                version: "1.36.0".to_string(),
                title: "Feature Update".to_string(),
                description: "New features and improvements for Office Suite".to_string(),
                size: 250000000,
                release_date: Utc::now(),
                security_update: false,
                critical: false,
                components: vec!["office-suite".to_string()],
            },
        ];

        self.update_manager.available_updates = updates.clone();
        Ok(updates)
    }

    pub fn install_update(&mut self, update_id: &str) -> Result<()> {
        if let Some(update) = self.update_manager.available_updates
            .iter()
            .find(|u| u.id == update_id) {
            
            let record = UpdateRecord {
                id: update.id.clone(),
                version: update.version.clone(),
                installed_date: Utc::now(),
                status: UpdateStatus::Successful,
                rollback_available: true,
            };

            self.update_manager.update_history.push(record);
            
            for component_id in &update.components {
                if let Some(component) = self.components.iter_mut()
                    .find(|c| c.id == *component_id) {
                    component.version = update.version.clone();
                    component.status = ComponentStatus::Running;
                }
            }

            self.update_manager.available_updates.retain(|u| u.id != update_id);
        }

        Ok(())
    }

    pub fn rollback_update(&mut self, update_id: &str) -> Result<()> {
        if let Some(record) = self.update_manager.update_history.iter_mut()
            .find(|r| r.id == update_id && r.rollback_available) {
            
            record.status = UpdateStatus::RolledBack;
            
            for component in &mut self.components {
                component.version = PIOS_VERSION.to_string();
            }
        }

        Ok(())
    }

    pub fn get_system_info(&self) -> HashMap<String, String> {
        let mut info = HashMap::new();
        
        info.insert("OS Name".to_string(), "piOS".to_string());
        info.insert("Version".to_string(), self.version.clone());
        info.insert("Build".to_string(), self.build_number.clone());
        info.insert("Architecture".to_string(), self.kernel_info.architecture.clone());
        info.insert("Kernel".to_string(), format!("{} {}", self.kernel_info.name, self.kernel_info.version));
        info.insert("CPU".to_string(), format!("{} ({} cores)", self.hardware_info.cpu.model, self.hardware_info.cpu.cores));
        info.insert("Memory".to_string(), format!("{:.1} GB", self.hardware_info.memory.total as f64 / 1024.0 / 1024.0 / 1024.0));
        
        info
    }

    pub fn restart_component(&mut self, component_id: &str) -> Result<()> {
        if let Some(component) = self.components.iter_mut()
            .find(|c| c.id == component_id) {
            
            component.status = ComponentStatus::Stopped;
            std::thread::sleep(std::time::Duration::from_millis(100));
            component.status = ComponentStatus::Running;
        }

        Ok(())
    }

    pub fn get_component_status(&self) -> &Vec<SystemComponent> {
        &self.components
    }

    pub fn enable_auto_update(&mut self, enabled: bool) {
        self.update_manager.auto_update_enabled = enabled;
    }

    pub fn set_update_channel(&mut self, channel: UpdateChannel) {
        self.update_manager.update_channel = channel;
    }
}

impl UpdateManager {
    pub fn new() -> Self {
        Self {
            available_updates: Vec::new(),
            update_history: Vec::new(),
            auto_update_enabled: false,
            update_channel: UpdateChannel::Stable,
        }
    }
}
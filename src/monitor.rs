use serde::{Deserialize, Serialize};
use anyhow::Result;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub cpu_usage: f64,
    pub memory_usage: MemoryInfo,
    pub disk_usage: Vec<DiskInfo>,
    pub network_usage: NetworkInfo,
    pub processes: Vec<ProcessInfo>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total: u64,
    pub used: u64,
    pub available: u64,
    pub percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub total: u64,
    pub used: u64,
    pub available: u64,
    pub percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInfo {
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub packets_sent: u64,
    pub packets_received: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f64,
    pub memory_usage: u64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRule {
    pub id: String,
    pub name: String,
    pub metric_type: String,
    pub threshold: f64,
    pub comparison: ComparisonType,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComparisonType {
    GreaterThan,
    LessThan,
    Equals,
}

pub struct SystemMonitor {
    alerts: Vec<AlertRule>,
    metrics_history: Vec<SystemMetrics>,
    max_history_size: usize,
}

impl SystemMonitor {
    pub fn new() -> Self {
        Self {
            alerts: Vec::new(),
            metrics_history: Vec::new(),
            max_history_size: 1000,
        }
    }

    pub fn get_current_metrics(&self) -> Result<SystemMetrics> {
        let metrics = SystemMetrics {
            cpu_usage: self.get_cpu_usage()?,
            memory_usage: self.get_memory_info()?,
            disk_usage: self.get_disk_info()?,
            network_usage: self.get_network_info()?,
            processes: self.get_process_info()?,
            timestamp: Utc::now(),
        };

        Ok(metrics)
    }

    fn get_cpu_usage(&self) -> Result<f64> {
        use std::process::Command;
        
        let output = Command::new("sh")
            .arg("-c")
            .arg("top -l 1 | grep 'CPU usage' | awk '{print $3}' | sed 's/%//'")
            .output()?;

        let cpu_str = String::from_utf8(output.stdout)?;
        let cpu_usage = cpu_str.trim().parse::<f64>().unwrap_or(0.0);
        
        Ok(cpu_usage)
    }

    fn get_memory_info(&self) -> Result<MemoryInfo> {
        use std::process::Command;
        
        let output = Command::new("vm_stat").output()?;
        let vm_stat = String::from_utf8(output.stdout)?;
        
        let mut total = 0u64;
        let mut used = 0u64;
        
        for line in vm_stat.lines() {
            if line.contains("Pages free") {
                if let Some(value) = self.extract_pages_value(line) {
                    total += value * 4096;
                }
            } else if line.contains("Pages active") || line.contains("Pages inactive") ||
                      line.contains("Pages speculative") || line.contains("Pages wired down") {
                if let Some(value) = self.extract_pages_value(line) {
                    used += value * 4096;
                }
            }
        }

        let available = if total > used { total - used } else { 0 };
        let percentage = if total > 0 { (used as f64 / total as f64) * 100.0 } else { 0.0 };

        Ok(MemoryInfo {
            total,
            used,
            available,
            percentage,
        })
    }

    fn extract_pages_value(&self, line: &str) -> Option<u64> {
        line.split_whitespace()
            .nth(2)?
            .trim_end_matches('.')
            .parse()
            .ok()
    }

    fn get_disk_info(&self) -> Result<Vec<DiskInfo>> {
        use std::process::Command;
        
        let output = Command::new("df")
            .arg("-h")
            .output()?;

        let df_output = String::from_utf8(output.stdout)?;
        let mut disks = Vec::new();

        for line in df_output.lines().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 6 {
                let name = parts[0].to_string();
                let mount_point = parts[5].to_string();
                let total = self.parse_disk_size(parts[1]).unwrap_or(0);
                let used = self.parse_disk_size(parts[2]).unwrap_or(0);
                let available = self.parse_disk_size(parts[3]).unwrap_or(0);
                let percentage = parts[4].trim_end_matches('%').parse::<f64>().unwrap_or(0.0);

                disks.push(DiskInfo {
                    name,
                    mount_point,
                    total,
                    used,
                    available,
                    percentage,
                });
            }
        }

        Ok(disks)
    }

    fn parse_disk_size(&self, size_str: &str) -> Option<u64> {
        let size_str = size_str.trim();
        let (number, suffix) = if size_str.ends_with("Ti") {
            (size_str.trim_end_matches("Ti"), 1024u64.pow(4))
        } else if size_str.ends_with("Gi") {
            (size_str.trim_end_matches("Gi"), 1024u64.pow(3))
        } else if size_str.ends_with("Mi") {
            (size_str.trim_end_matches("Mi"), 1024u64.pow(2))
        } else if size_str.ends_with("Ki") {
            (size_str.trim_end_matches("Ki"), 1024)
        } else {
            (size_str, 1)
        };

        number.parse::<f64>().ok().map(|n| (n * suffix as f64) as u64)
    }

    fn get_network_info(&self) -> Result<NetworkInfo> {
        Ok(NetworkInfo {
            bytes_sent: 0,
            bytes_received: 0,
            packets_sent: 0,
            packets_received: 0,
        })
    }

    fn get_process_info(&self) -> Result<Vec<ProcessInfo>> {
        use std::process::Command;
        
        let output = Command::new("ps")
            .arg("aux")
            .output()?;

        let ps_output = String::from_utf8(output.stdout)?;
        let mut processes = Vec::new();

        for line in ps_output.lines().skip(1).take(20) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 11 {
                let pid = parts[1].parse::<u32>().unwrap_or(0);
                let cpu_usage = parts[2].parse::<f64>().unwrap_or(0.0);
                let memory_usage = parts[5].parse::<u64>().unwrap_or(0) * 1024;
                let name = parts[10].to_string();

                processes.push(ProcessInfo {
                    pid,
                    name,
                    cpu_usage,
                    memory_usage,
                    status: "Running".to_string(),
                });
            }
        }

        Ok(processes)
    }

    pub fn add_alert(&mut self, alert: AlertRule) {
        self.alerts.push(alert);
    }

    pub fn check_alerts(&self, metrics: &SystemMetrics) -> Vec<String> {
        let mut triggered_alerts = Vec::new();

        for alert in &self.alerts {
            if !alert.enabled {
                continue;
            }

            let value = match alert.metric_type.as_str() {
                "cpu" => metrics.cpu_usage,
                "memory" => metrics.memory_usage.percentage,
                _ => continue,
            };

            let triggered = match alert.comparison {
                ComparisonType::GreaterThan => value > alert.threshold,
                ComparisonType::LessThan => value < alert.threshold,
                ComparisonType::Equals => (value - alert.threshold).abs() < 0.1,
            };

            if triggered {
                triggered_alerts.push(format!("Alert: {} - {} is {}", alert.name, alert.metric_type, value));
            }
        }

        triggered_alerts
    }

    pub fn add_metrics(&mut self, metrics: SystemMetrics) {
        self.metrics_history.push(metrics);
        
        if self.metrics_history.len() > self.max_history_size {
            self.metrics_history.remove(0);
        }
    }

    pub fn get_metrics_history(&self) -> &Vec<SystemMetrics> {
        &self.metrics_history
    }
}
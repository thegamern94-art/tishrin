use crate::models::{ProcessMetric, TelemetrySnapshot};
use std::collections::VecDeque;
use std::sync::Mutex;
use sysinfo::{Disks, Networks, System};

pub struct TelemetryService {
    sys: Mutex<System>,
    networks: Mutex<Networks>,
    disks: Mutex<Disks>,
    cpu_history: Mutex<VecDeque<f32>>,
}

impl TelemetryService {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        let networks = Networks::new_with_refreshed_list();
        let disks = Disks::new_with_refreshed_list();
        Self {
            sys: Mutex::new(sys),
            networks: Mutex::new(networks),
            disks: Mutex::new(disks),
            cpu_history: Mutex::new(VecDeque::with_capacity(28)),
        }
    }

    pub fn snapshot(&self) -> TelemetrySnapshot {
        let (cpu_percent, mem_used, mem_total, top_cpu, top_mem) = {
            let mut sys = self.sys.lock().unwrap();
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
            let cpu = sys.global_cpu_usage().clamp(0.0, 100.0);
            let used = sys.used_memory() as f32 / (1024.0 * 1024.0 * 1024.0);
            let total = (sys.total_memory() as f32 / (1024.0 * 1024.0 * 1024.0)).max(0.1);

            let mut procs: Vec<ProcessMetric> = sys
                .processes()
                .values()
                .map(|p| ProcessMetric {
                    name: p.name().to_string_lossy().to_string(),
                    cpu_percent: p.cpu_usage(),
                    memory_mb: p.memory() as f32 / (1024.0 * 1024.0),
                })
                .collect();

            procs.sort_by(|a, b| b.cpu_percent.partial_cmp(&a.cpu_percent).unwrap_or(std::cmp::Ordering::Equal));
            let top_cpu = procs.iter().take(5).cloned().collect();

            procs.sort_by(|a, b| b.memory_mb.partial_cmp(&a.memory_mb).unwrap_or(std::cmp::Ordering::Equal));
            let top_mem = procs.iter().take(5).cloned().collect();

            (cpu, used, total, top_cpu, top_mem)
        };

        let history = {
            let mut h = self.cpu_history.lock().unwrap();
            if h.len() >= 24 {
                h.pop_front();
            }
            h.push_back(cpu_percent);
            h.iter().copied().collect::<Vec<f32>>()
        };

        let (net_rx, net_tx) = {
            let mut nets = self.networks.lock().unwrap();
            nets.refresh(true);
            let mut rx = 0u64;
            let mut tx = 0u64;
            for (_name, data) in nets.iter() {
                rx += data.received();
                tx += data.transmitted();
            }
            (rx as f64 / 1024.0, tx as f64 / 1024.0)
        };

        let (disk_used, disk_total) = {
            let mut disks = self.disks.lock().unwrap();
            disks.refresh(true);
            let mut total = 0u64;
            let mut avail = 0u64;
            for d in disks.iter() {
                total += d.total_space();
                avail += d.available_space();
            }
            let total_gb = (total as f32 / (1024.0 * 1024.0 * 1024.0)).max(0.1);
            let used_gb = ((total.saturating_sub(avail)) as f32 / (1024.0 * 1024.0 * 1024.0)).max(0.0);
            (used_gb, total_gb)
        };

        let (battery_percent, battery_charging, battery_minutes_left, power_saver) = read_battery();

        TelemetrySnapshot {
            cpu_percent,
            cpu_history: history,
            memory_percent: (mem_used / mem_total * 100.0).clamp(0.0, 100.0),
            memory_used_gb: (mem_used * 10.0).round() / 10.0,
            memory_total_gb: (mem_total * 10.0).round() / 10.0,
            disk_used_gb: disk_used.round(),
            disk_total_gb: disk_total.round(),
            disk_percent: (disk_used / disk_total * 100.0).clamp(0.0, 100.0),
            net_rx_kbps: (net_rx * 10.0).round() / 10.0,
            net_tx_kbps: (net_tx * 10.0).round() / 10.0,
            uptime_secs: System::uptime(),
            battery_percent,
            battery_charging,
            battery_minutes_left,
            power_saver,
            top_cpu_apps: top_cpu,
            top_memory_apps: top_mem,
        }
    }
}

pub fn read_battery() -> (Option<u8>, bool, Option<u32>, bool) {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        let mut status = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut status).is_ok() {
            // BatteryFlag 128 (0x80) = no system battery (desktop PC), 255 = unknown
            let no_battery = (status.BatteryFlag & 128) != 0
                || status.BatteryFlag == 255
                || status.BatteryLifePercent > 100;
            if no_battery {
                return (None, true, None, false);
            }
            let pct = Some(status.BatteryLifePercent);
            let charging = status.ACLineStatus == 1;
            let mins = if status.BatteryLifeTime != u32::MAX && status.BatteryLifeTime > 0 {
                Some(status.BatteryLifeTime / 60)
            } else {
                None
            };
            let saver = status.SystemStatusFlag == 1;
            return (pct, charging, mins, saver);
        }
    }
    (None, true, None, false)
}

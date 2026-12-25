use crate::models::{ProcessMetric, TelemetrySnapshot, TempReading};
use std::collections::VecDeque;
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use sysinfo::{
    CpuRefreshKind, Disks, MemoryRefreshKind, Networks, ProcessRefreshKind, RefreshKind, System,
};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

struct StaticHwInfo {
    ram_info: String,
    display_info: String,
    net_adapter: String,
    net_ip: String,
    net_gateway: String,
    net_dns: String,
}

static STATIC_HW: OnceLock<StaticHwInfo> = OnceLock::new();

fn query_static_hw() -> StaticHwInfo {
    #[cfg(windows)]
    {
        let script = r#"
$ram = @(Get-CimInstance Win32_PhysicalMemory -ErrorAction SilentlyContinue)
$ramInfo = if ($ram.Count -gt 0) {
  $gb = [math]::Round($ram[0].Capacity / 1GB)
  $spd = $ram[0].Speed
  "$($ram.Count) x $gb GB at $spd MHz"
} else { '' }
$vc = Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | Select-Object -First 1
$disp = if ($vc -and $vc.CurrentHorizontalResolution) {
  "$($vc.CurrentHorizontalResolution) x $($vc.CurrentVerticalResolution) at $($vc.CurrentRefreshRate) Hz"
} else { '' }
$nc = Get-NetIPConfiguration -ErrorAction SilentlyContinue | Where-Object { $_.IPv4DefaultGateway } | Select-Object -First 1
$ad = if ($nc) { $nc.InterfaceAlias } else { '' }
$ip = if ($nc) { $nc.IPv4Address.IPAddress } else { '' }
$gw = if ($nc) { $nc.IPv4DefaultGateway.NextHop } else { '' }
$dns = if ($nc) { ($nc.DNSServer.ServerAddresses | Where-Object { $_ -match '^\d+\.' } | Select-Object -First 2) -join ', ' } else { '' }
Write-Output "$ramInfo|$disp|$ad|$ip|$gw|$dns"
"#;
        if let Ok(out) = Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let line = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() >= 6 {
                return StaticHwInfo {
                    ram_info: parts[0].to_string(),
                    display_info: parts[1].to_string(),
                    net_adapter: parts[2].to_string(),
                    net_ip: parts[3].to_string(),
                    net_gateway: parts[4].to_string(),
                    net_dns: parts[5].to_string(),
                };
            }
        }
    }
    StaticHwInfo {
        ram_info: String::new(),
        display_info: String::new(),
        net_adapter: String::new(),
        net_ip: String::new(),
        net_gateway: String::new(),
        net_dns: String::new(),
    }
}

fn static_hw() -> &'static StaticHwInfo {
    STATIC_HW.get_or_init(query_static_hw)
}

#[derive(Default, Clone)]
struct GpuReading {
    name: Option<String>,
    util: Option<f32>,
    vram_used_mb: Option<u64>,
    vram_total_mb: Option<u64>,
    temp_c: Option<f32>,
}

/// Reads ACPI thermal zones via Windows PDH (`\Thermal Zone Information(*)\High Precision Temperature`).
/// Works without Administrator rights and spawns no subprocess.
#[cfg(windows)]
fn query_thermal_zones() -> Vec<(String, f32)> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Performance::{
        PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData,
        PdhGetFormattedCounterArrayW, PdhOpenQueryW, PDH_FMT_COUNTERVALUE_ITEM_W,
        PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY,
    };

    const PDH_MORE_DATA: u32 = 0x8000_07D2;

    let mut out = Vec::new();
    unsafe {
        let mut query = PDH_HQUERY::default();
        if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 {
            return out;
        }
        let path: Vec<u16> = "\\Thermal Zone Information(*)\\High Precision Temperature\0"
            .encode_utf16()
            .collect();
        let mut counter = PDH_HCOUNTER::default();
        if PdhAddEnglishCounterW(query, PCWSTR(path.as_ptr()), 0, &mut counter) != 0 {
            let _ = PdhCloseQuery(query);
            return out;
        }
        if PdhCollectQueryData(query) != 0 {
            let _ = PdhCloseQuery(query);
            return out;
        }

        let mut buf_size: u32 = 0;
        let mut item_count: u32 = 0;
        let st = PdhGetFormattedCounterArrayW(
            counter,
            PDH_FMT_DOUBLE,
            &mut buf_size,
            &mut item_count,
            None,
        );
        if (st == PDH_MORE_DATA || st == 0) && buf_size > 0 {
            // Allocate 8-byte aligned buffer large enough for PDH_FMT_COUNTERVALUE_ITEM_W array
            let words = (buf_size as usize + 7) / 8;
            let mut raw = vec![0u64; words];
            let items_ptr = raw.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            let st2 = PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut buf_size,
                &mut item_count,
                Some(items_ptr),
            );
            if st2 == 0 {
                let slice = std::slice::from_raw_parts(items_ptr, item_count as usize);
                for it in slice {
                    let v = it.FmtValue.Anonymous.doubleValue;
                    if !v.is_finite() || v <= 0.0 {
                        continue;
                    }
                    // High Precision Temperature is tenths of Kelvin (e.g. 3212 -> 48.1°C).
                    let kelvin = if v > 1000.0 { v / 10.0 } else { v };
                    let c = (kelvin - 273.15) as f32;
                    if !(5.0..=120.0).contains(&c) {
                        continue;
                    }
                    let name = if it.szName.is_null() {
                        String::new()
                    } else {
                        it.szName.to_string().unwrap_or_default()
                    };
                    out.push((name, (c * 10.0).round() / 10.0));
                }
            }
        }
        let _ = PdhCloseQuery(query);
    }
    out
}

#[cfg(not(windows))]
fn query_thermal_zones() -> Vec<(String, f32)> {
    Vec::new()
}

fn query_nvidia_gpu() -> GpuReading {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("nvidia-smi");
        cmd.args([
            "--query-gpu=name,utilization.gpu,memory.used,memory.total,temperature.gpu",
            "--format=csv,noheader,nounits",
        ])
        .creation_flags(CREATE_NO_WINDOW);
        if let Ok(out) = cmd.output() {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout);
                if let Some(first) = s.lines().next() {
                    let parts: Vec<&str> = first.split(',').map(|x| x.trim()).collect();
                    if parts.len() >= 5 {
                        return GpuReading {
                            name: Some(parts[0].to_string()),
                            util: parts[1].parse::<f32>().ok().map(|v| v.clamp(0.0, 100.0)),
                            vram_used_mb: parts[2].parse::<u64>().ok(),
                            vram_total_mb: parts[3].parse::<u64>().ok(),
                            temp_c: parts[4].parse::<f32>().ok(),
                        };
                    }
                }
            }
        }
    }
    GpuReading::default()
}

pub struct TelemetryService {
    sys: Mutex<System>,
    networks: Mutex<Networks>,
    disks: Mutex<Disks>,
    cpu_history: Mutex<VecDeque<f32>>,
    gpu_history: Mutex<VecDeque<f32>>,
    net_rx_history: Mutex<VecDeque<f64>>,
    net_tx_history: Mutex<VecDeque<f64>>,
    last_gpu: Mutex<(u64, GpuReading)>,
}

impl TelemetryService {
    pub fn new() -> Self {
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything())
                .with_processes(ProcessRefreshKind::nothing().with_cpu().with_memory()),
        );
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        let networks = Networks::new_with_refreshed_list();
        let disks = Disks::new_with_refreshed_list();
        // Warm static hardware cache in background once
        std::thread::spawn(|| {
            let _ = static_hw();
        });
        Self {
            sys: Mutex::new(sys),
            networks: Mutex::new(networks),
            disks: Mutex::new(disks),
            cpu_history: Mutex::new(VecDeque::with_capacity(28)),
            gpu_history: Mutex::new(VecDeque::with_capacity(28)),
            net_rx_history: Mutex::new(VecDeque::with_capacity(20)),
            net_tx_history: Mutex::new(VecDeque::with_capacity(20)),
            last_gpu: Mutex::new((0, GpuReading::default())),
        }
    }

    pub fn snapshot(&self) -> TelemetrySnapshot {
        let (
            cpu_percent,
            cpu_per_core,
            cpu_name,
            cpu_cores,
            cpu_threads,
            cpu_mhz,
            process_count,
            mem_used,
            mem_free,
            mem_total,
            swap_used,
            swap_total,
            top_cpu,
            top_mem,
        ) = {
            let mut sys = self.sys.lock().unwrap();
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            sys.refresh_processes_specifics(
                sysinfo::ProcessesToUpdate::All,
                true,
                ProcessRefreshKind::nothing().with_cpu().with_memory(),
            );
            let cpu = sys.global_cpu_usage().clamp(0.0, 100.0);
            let per_core: Vec<f32> = sys
                .cpus()
                .iter()
                .map(|c| c.cpu_usage().clamp(0.0, 100.0))
                .collect();
            let c_name = sys
                .cpus()
                .first()
                .map(|c| c.brand().trim().to_string())
                .unwrap_or_default();
            let c_threads = sys.cpus().len();
            let c_cores = sys.physical_core_count().unwrap_or(c_threads);
            let c_mhz = sys.cpus().first().map(|c| c.frequency()).unwrap_or(0);
            let proc_cnt = sys.processes().len() as u32;

            let used = sys.used_memory() as f32 / (1024.0 * 1024.0 * 1024.0);
            let avail = sys.available_memory() as f32 / (1024.0 * 1024.0 * 1024.0);
            let total = (sys.total_memory() as f32 / (1024.0 * 1024.0 * 1024.0)).max(0.1);
            let s_used = sys.used_swap() as f32 / (1024.0 * 1024.0 * 1024.0);
            let s_total = sys.total_swap() as f32 / (1024.0 * 1024.0 * 1024.0);

            let mut procs: Vec<ProcessMetric> = sys
                .processes()
                .values()
                .map(|p| ProcessMetric {
                    name: p.name().to_string_lossy().to_string(),
                    cpu_percent: p.cpu_usage(),
                    memory_mb: p.memory() as f32 / (1024.0 * 1024.0),
                })
                .collect();

            procs.sort_by(|a, b| {
                b.cpu_percent
                    .partial_cmp(&a.cpu_percent)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let top_cpu = procs.iter().take(5).cloned().collect();

            procs.sort_by(|a, b| {
                b.memory_mb
                    .partial_cmp(&a.memory_mb)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let top_mem = procs.iter().take(5).cloned().collect();

            (
                cpu, per_core, c_name, c_cores, c_threads, c_mhz, proc_cnt, used, avail, total,
                s_used, s_total, top_cpu, top_mem,
            )
        };

        let history = {
            let mut h = self.cpu_history.lock().unwrap();
            if h.len() >= 24 {
                h.pop_front();
            }
            h.push_back(cpu_percent);
            h.iter().copied().collect::<Vec<f32>>()
        };

        let (net_rx, net_tx, tot_rx_gb, tot_tx_gb) = {
            let mut nets = self.networks.lock().unwrap();
            nets.refresh(true);
            let mut rx = 0u64;
            let mut tx = 0u64;
            let mut trx = 0u64;
            let mut ttx = 0u64;
            for (_name, data) in nets.iter() {
                rx += data.received();
                tx += data.transmitted();
                trx += data.total_received();
                ttx += data.total_transmitted();
            }
            (
                rx as f64 / 1024.0,
                tx as f64 / 1024.0,
                trx as f64 / (1024.0 * 1024.0 * 1024.0),
                ttx as f64 / (1024.0 * 1024.0 * 1024.0),
            )
        };

        let net_rx_hist = {
            let mut h = self.net_rx_history.lock().unwrap();
            if h.len() >= 18 {
                h.pop_front();
            }
            h.push_back(net_rx);
            h.iter().copied().collect::<Vec<f64>>()
        };
        let net_tx_hist = {
            let mut h = self.net_tx_history.lock().unwrap();
            if h.len() >= 18 {
                h.pop_front();
            }
            h.push_back(net_tx);
            h.iter().copied().collect::<Vec<f64>>()
        };

        let (disk_used, disk_free, disk_total) = {
            let mut disks = self.disks.lock().unwrap();
            disks.refresh(true);
            let mut total = 0u64;
            let mut avail = 0u64;
            for d in disks.iter() {
                total += d.total_space();
                avail += d.available_space();
            }
            let total_gb = (total as f32 / (1024.0 * 1024.0 * 1024.0)).max(0.1);
            let free_gb = avail as f32 / (1024.0 * 1024.0 * 1024.0);
            let used_gb = ((total.saturating_sub(avail)) as f32 / (1024.0 * 1024.0 * 1024.0)).max(0.0);
            (used_gb, free_gb, total_gb)
        };

        // Lightweight GPU reading cached for 4s
        let now_sec = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let gpu = {
            let mut guard = self.last_gpu.lock().unwrap();
            if now_sec.saturating_sub(guard.0) >= 4 || guard.1.name.is_none() {
                let fresh = query_nvidia_gpu();
                *guard = (now_sec, fresh.clone());
                fresh
            } else {
                guard.1.clone()
            }
        };
        let gpu_history = {
            let mut h = self.gpu_history.lock().unwrap();
            if h.len() >= 24 {
                h.pop_front();
            }
            h.push_back(gpu.util.unwrap_or(0.0));
            h.iter().copied().collect::<Vec<f32>>()
        };

        let zones = query_thermal_zones();
        // Prefer the THRM ACPI zone for CPU; otherwise fall back to the warmest valid thermal zone.
        let cpu_zone_idx = zones
            .iter()
            .position(|(n, _)| n.to_ascii_lowercase().contains("thrm"))
            .or_else(|| {
                zones
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1 .1.partial_cmp(&b.1 .1).unwrap_or(std::cmp::Ordering::Equal))
                    .map(|(i, _)| i)
            });
        let cpu_temp_c = cpu_zone_idx.map(|i| zones[i].1);

        let mut temps = Vec::new();
        if let Some(ct) = cpu_temp_c {
            temps.push(TempReading {
                label: "CPU".into(),
                celsius: ct,
            });
        }
        if let Some(gt) = gpu.temp_c {
            temps.push(TempReading {
                label: gpu
                    .name
                    .clone()
                    .unwrap_or_else(|| "GPU".into())
                    .replace("NVIDIA GeForce ", ""),
                celsius: (gt * 10.0).round() / 10.0,
            });
        }
        for (i, (name, c)) in zones.iter().enumerate() {
            if Some(i) == cpu_zone_idx {
                continue;
            }
            let short = name
                .rsplit('.')
                .next()
                .unwrap_or(name)
                .trim()
                .to_ascii_uppercase();
            let label = if short.is_empty() {
                "Board".into()
            } else {
                format!("Board ({short})")
            };
            temps.push(TempReading { label, celsius: *c });
        }

        let hw = STATIC_HW.get();
        let (battery_percent, battery_charging, battery_minutes_left, power_saver) = read_battery();

        TelemetrySnapshot {
            cpu_percent,
            cpu_history: history,
            cpu_per_core,
            cpu_name,
            cpu_cores,
            cpu_threads,
            cpu_mhz,
            process_count,
            memory_percent: (mem_used / mem_total * 100.0).clamp(0.0, 100.0),
            memory_used_gb: (mem_used * 10.0).round() / 10.0,
            memory_free_gb: (mem_free * 10.0).round() / 10.0,
            memory_total_gb: (mem_total * 10.0).round() / 10.0,
            memory_swap_used_gb: (swap_used * 10.0).round() / 10.0,
            memory_swap_total_gb: (swap_total * 10.0).round() / 10.0,
            ram_info: hw.map(|x| x.ram_info.clone()).unwrap_or_default(),
            disk_used_gb: disk_used.round(),
            disk_total_gb: disk_total.round(),
            disk_free_gb: disk_free.round(),
            disk_percent: (disk_used / disk_total * 100.0).clamp(0.0, 100.0),
            net_rx_kbps: (net_rx * 10.0).round() / 10.0,
            net_tx_kbps: (net_tx * 10.0).round() / 10.0,
            net_rx_history: net_rx_hist,
            net_tx_history: net_tx_hist,
            net_total_rx_gb: (tot_rx_gb * 100.0).round() / 100.0,
            net_total_tx_gb: (tot_tx_gb * 100.0).round() / 100.0,
            net_adapter: hw.map(|x| x.net_adapter.clone()).unwrap_or_default(),
            net_ip: hw.map(|x| x.net_ip.clone()).unwrap_or_default(),
            net_gateway: hw.map(|x| x.net_gateway.clone()).unwrap_or_default(),
            net_dns: hw.map(|x| x.net_dns.clone()).unwrap_or_default(),
            gpu_name: gpu.name,
            gpu_percent: gpu.util,
            gpu_history,
            gpu_vram_used_mb: gpu.vram_used_mb,
            gpu_vram_total_mb: gpu.vram_total_mb,
            gpu_temp_c: gpu.temp_c,
            cpu_temp_c,
            display_info: hw.map(|x| x.display_info.clone()).unwrap_or_default(),
            temps,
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

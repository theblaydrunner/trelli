use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceRamInfo {
    pub service_id: String,
    pub ram_mb: f64,
    pub shared_renderer: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RamStats {
    pub root_private_mb: f64,
    pub total_private_mb: f64,
    pub total_working_set_mb: f64,
    pub engine_shared_mb: f64,
    pub system_ram_gb: f64,
    pub system_ram_pct: f64,
    pub process_count: usize,
    pub level: String, // "ok" | "warn" | "high"
    pub service_ram: Vec<ServiceRamInfo>,
}

#[cfg(windows)]
fn collect_tree_pids() -> (u32, std::collections::HashSet<u32>) {
    use std::collections::{HashMap, HashSet};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let root_pid = std::process::id();
    let mut children_map: HashMap<u32, Vec<u32>> = HashMap::new();

    unsafe {
        if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    children_map
                        .entry(entry.th32ParentProcessID)
                        .or_default()
                        .push(entry.th32ProcessID);
                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }
    }

    let mut tree_pids: HashSet<u32> = HashSet::new();
    let mut queue = vec![root_pid];
    while let Some(pid) = queue.pop() {
        if tree_pids.insert(pid) {
            if let Some(kids) = children_map.get(&pid) {
                queue.extend(kids.iter().copied());
            }
        }
    }

    (root_pid, tree_pids)
}

#[cfg(windows)]
pub fn collect_ram_stats() -> RamStats {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2,
    };
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    let (root_pid, tree_pids) = collect_tree_pids();

    let mut root_priv_ws_bytes = 0u64;
    let mut total_commit_bytes = 0u64;
    let mut total_priv_ws_bytes = 0u64;

    for &pid in &tree_pids {
        unsafe {
            if let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                // PROCESS_MEMORY_COUNTERS_EX2 gives PrivateWorkingSetSize — the exact same
                // "Memory (active private working set)" metric shown in Windows Task Manager,
                // without double-counting shared Chromium DLLs across child processes.
                let mut pmc2 = PROCESS_MEMORY_COUNTERS_EX2::default();
                let size2 = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
                pmc2.cb = size2;
                if K32GetProcessMemoryInfo(handle, &mut pmc2 as *mut _ as *mut _, size2).as_bool() {
                    let priv_ws = pmc2.PrivateWorkingSetSize as u64;
                    let commit_b = pmc2.PrivateUsage as u64;
                    total_priv_ws_bytes = total_priv_ws_bytes.saturating_add(priv_ws);
                    total_commit_bytes = total_commit_bytes.saturating_add(commit_b);
                    if pid == root_pid {
                        root_priv_ws_bytes = priv_ws;
                    }
                } else {
                    let mut pmc = PROCESS_MEMORY_COUNTERS_EX::default();
                    let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
                    pmc.cb = size;
                    if K32GetProcessMemoryInfo(handle, &mut pmc as *mut _ as *mut _, size).as_bool()
                    {
                        let ws_b = pmc.WorkingSetSize as u64;
                        let commit_b = pmc.PrivateUsage as u64;
                        total_priv_ws_bytes = total_priv_ws_bytes.saturating_add(ws_b);
                        total_commit_bytes = total_commit_bytes.saturating_add(commit_b);
                        if pid == root_pid {
                            root_priv_ws_bytes = ws_b;
                        }
                    }
                }
                let _ = CloseHandle(handle);
            }
        }
    }

    let mut sys_total_bytes = 0u64;
    unsafe {
        let mut ms = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut ms).is_ok() {
            sys_total_bytes = ms.ullTotalPhys;
        }
    }

    let to_mb = |b: u64| ((b as f64 / (1024.0 * 1024.0)) * 10.0).round() / 10.0;
    let total_private_mb = to_mb(total_commit_bytes);
    let total_working_set_mb = to_mb(total_priv_ws_bytes);
    let system_ram_gb = if sys_total_bytes > 0 {
        ((sys_total_bytes as f64 / (1024.0 * 1024.0 * 1024.0)) * 10.0).round() / 10.0
    } else {
        0.0
    };
    let system_ram_pct = if sys_total_bytes > 0 {
        ((total_priv_ws_bytes as f64 / sys_total_bytes as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    // Clinical color coding based on true Private Working Set (Task Manager RAM) & system %
    let level = if total_working_set_mb >= 1400.0 || system_ram_pct >= 12.0 {
        "high"
    } else if total_working_set_mb >= 750.0 || system_ram_pct >= 6.0 {
        "warn"
    } else {
        "ok"
    }
    .to_string();

    RamStats {
        root_private_mb: to_mb(root_priv_ws_bytes),
        total_private_mb,
        total_working_set_mb,
        engine_shared_mb: (total_working_set_mb - to_mb(root_priv_ws_bytes)).max(0.0),
        system_ram_gb,
        system_ram_pct,
        process_count: tree_pids.len(),
        level,
        service_ram: Vec::new(),
    }
}

#[cfg(windows)]
pub fn process_private_ws_bytes(pid: u32) -> u64 {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2,
    };
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return 0;
        };
        let mut pmc2 = PROCESS_MEMORY_COUNTERS_EX2::default();
        let size2 = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
        pmc2.cb = size2;
        let bytes =
            if K32GetProcessMemoryInfo(handle, &mut pmc2 as *mut _ as *mut _, size2).as_bool() {
                pmc2.PrivateWorkingSetSize as u64
            } else {
                let mut pmc = PROCESS_MEMORY_COUNTERS_EX::default();
                let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
                pmc.cb = size;
                if K32GetProcessMemoryInfo(handle, &mut pmc as *mut _ as *mut _, size).as_bool() {
                    pmc.WorkingSetSize as u64
                } else {
                    0
                }
            };
        let _ = CloseHandle(handle);
        bytes
    }
}

#[cfg(not(windows))]
pub fn process_private_ws_bytes(_pid: u32) -> u64 {
    0
}

fn base_domain_simple(host: &str) -> String {
    let lower = host.to_ascii_lowercase();
    let parts: Vec<&str> = lower.split('.').collect();
    if parts.len() >= 2 {
        format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1])
    } else {
        lower
    }
}

/// Enriches `RamStats` with per-service Private Working Set attribution using live
/// WebView2 renderer PID → frame host mappings (`GetProcessExtendedInfos`).
pub fn collect_ram_stats_with_attribution(
    renderer_hosts: &[(u32, Vec<String>)],
    services: &[(String, String)], // (service_id, base_host)
) -> RamStats {
    use std::collections::{HashMap, HashSet};

    let mut stats = collect_ram_stats();
    if renderer_hosts.is_empty() || services.is_empty() {
        return stats;
    }

    let svc_domains: Vec<(String, String)> = services
        .iter()
        .map(|(id, host)| (id.clone(), base_domain_simple(host)))
        .collect();

    let mut svc_bytes: HashMap<String, u64> = HashMap::new();
    let mut svc_shared: HashSet<String> = HashSet::new();
    let mut seen_pids: HashSet<u32> = HashSet::new();
    let mut total_attributed_bytes: u64 = 0;

    for (pid, hosts) in renderer_hosts {
        if !seen_pids.insert(*pid) {
            continue;
        }
        let pid_domains: HashSet<String> = hosts.iter().map(|h| base_domain_simple(h)).collect();
        let matched_ids: Vec<&String> = svc_domains
            .iter()
            .filter(|(_, d)| pid_domains.contains(d))
            .map(|(id, _)| id)
            .collect();
        if matched_ids.is_empty() {
            continue;
        }
        let bytes = process_private_ws_bytes(*pid);
        if bytes == 0 {
            continue;
        }
        total_attributed_bytes = total_attributed_bytes.saturating_add(bytes);
        let share = bytes / (matched_ids.len() as u64);
        let is_shared = matched_ids.len() > 1;
        for id in matched_ids {
            *svc_bytes.entry(id.clone()).or_insert(0) += share;
            if is_shared {
                svc_shared.insert(id.clone());
            }
        }
    }

    let to_mb = |b: u64| ((b as f64 / (1024.0 * 1024.0)) * 10.0).round() / 10.0;
    let mut entries: Vec<ServiceRamInfo> = svc_bytes
        .into_iter()
        .map(|(service_id, b)| ServiceRamInfo {
            shared_renderer: svc_shared.contains(&service_id),
            service_id,
            ram_mb: to_mb(b),
        })
        .collect();
    entries.sort_by(|a, b| {
        b.ram_mb
            .partial_cmp(&a.ram_mb)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let attributed_mb = to_mb(total_attributed_bytes);
    stats.engine_shared_mb =
        (((stats.total_working_set_mb - stats.root_private_mb - attributed_mb).max(0.0)) * 10.0)
            .round()
            / 10.0;
    stats.service_ram = entries;
    stats
}

/// Returns Windows system memory load percentage (`0..=100`) from `GlobalMemoryStatusEx`.
#[cfg(windows)]
pub fn system_memory_load_percent() -> Option<u32> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    unsafe {
        let mut ms = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut ms).is_ok() {
            Some(ms.dwMemoryLoad)
        } else {
            None
        }
    }
}

#[cfg(not(windows))]
pub fn system_memory_load_percent() -> Option<u32> {
    None
}

/// Ask Windows to trim unused working-set pages across Trelli and its WebView2 child tree.
/// Called after sleeping services or minimizing to tray so physical RAM drops promptly.
#[cfg(windows)]
pub fn trim_process_tree_memory() {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::ProcessStatus::K32EmptyWorkingSet;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
    };

    let (_root_pid, tree_pids) = collect_tree_pids();
    for pid in tree_pids {
        unsafe {
            if let Ok(handle) = OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
                false,
                pid,
            ) {
                let _ = K32EmptyWorkingSet(handle);
                let _ = CloseHandle(handle);
            }
        }
    }
}

#[cfg(not(windows))]
pub fn trim_process_tree_memory() {}

/// Opens the native Windows Explorer folder picker (IFileOpenDialog + FOS_PICKFOLDERS).
#[cfg(windows)]
pub fn pick_folder_dialog() -> Option<String> {
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    };
    use windows::Win32::UI::Shell::{
        FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
    };

    unsafe {
        let hr_init = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let should_uninit = hr_init.is_ok();

        let result = (|| -> Option<String> {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL).ok()?;
            let opts = dialog.GetOptions().ok()?;
            dialog
                .SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)
                .ok()?;
            dialog.Show(None).ok()?;
            let item = dialog.GetResult().ok()?;
            let pwstr = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
            let path = pwstr.to_string().ok();
            CoTaskMemFree(Some(pwstr.0 as *const _));
            path
        })();

        if should_uninit {
            CoUninitialize();
        }
        result
    }
}

#[cfg(not(windows))]
pub fn pick_folder_dialog() -> Option<String> {
    None
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageStats {
    pub total_mb: f64,
    pub cache_mb: f64,
}

const SAFE_CACHE_DIR_NAMES: &[&str] = &[
    "Cache",
    "Code Cache",
    "GPUCache",
    "GrShaderCache",
    "GraphiteDawnCache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
    "CacheStorage",
    "ShaderCache",
];

fn dir_size_bytes(path: &std::path::Path) -> u64 {
    let mut total = 0u64;
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if let Ok(meta) = entry.metadata() {
            if meta.is_dir() {
                total = total.saturating_add(dir_size_bytes(&p));
            } else {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

fn walk_storage(path: &std::path::Path, in_cache: bool, total: &mut u64, cache: &mut u64) {
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_dir() {
            let name = entry.file_name();
            let is_cache_dir = in_cache
                || name
                    .to_str()
                    .map(|n| SAFE_CACHE_DIR_NAMES.contains(&n))
                    .unwrap_or(false);
            walk_storage(&p, is_cache_dir, total, cache);
        } else {
            let sz = meta.len();
            *total = total.saturating_add(sz);
            if in_cache {
                *cache = cache.saturating_add(sz);
            }
        }
    }
}

pub fn inspect_profile_storage(profiles_dir: &std::path::Path) -> StorageStats {
    let mut total = 0u64;
    let mut cache = 0u64;
    if profiles_dir.is_dir() {
        walk_storage(profiles_dir, false, &mut total, &mut cache);
    }
    let to_mb = |b: u64| ((b as f64 / (1024.0 * 1024.0)) * 10.0).round() / 10.0;
    StorageStats {
        total_mb: to_mb(total),
        cache_mb: to_mb(cache),
    }
}

fn clear_caches_recursive(path: &std::path::Path, freed: &mut u64) {
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_dir() {
            continue;
        }
        let is_cache = entry
            .file_name()
            .to_str()
            .map(|n| SAFE_CACHE_DIR_NAMES.contains(&n))
            .unwrap_or(false);
        if is_cache {
            let sz = dir_size_bytes(&p);
            if std::fs::remove_dir_all(&p).is_ok() {
                *freed = freed.saturating_add(sz);
            }
        } else {
            clear_caches_recursive(&p, freed);
        }
    }
}

/// Clears only Chromium cache directories inside `profiles/` — never touches Cookies, Local Storage, or logins.
pub fn clear_profile_caches(profiles_dir: &std::path::Path) -> f64 {
    let mut freed = 0u64;
    if profiles_dir.is_dir() {
        clear_caches_recursive(profiles_dir, &mut freed);
    }
    ((freed as f64 / (1024.0 * 1024.0)) * 10.0).round() / 10.0
}

/// Registers a native Win32 global hotkey (`Ctrl+Alt+T`) on a lightweight background thread
/// to summon or hide Trelli from anywhere in Windows (zero extra crates).
#[cfg(windows)]
pub fn start_global_hotkey_listener(
    app: tauri::AppHandle,
    enabled: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    use std::sync::atomic::Ordering;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

    std::thread::spawn(move || unsafe {
        let mods = HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0 | MOD_NOREPEAT.0);
        // 0x54 = 'T'
        if RegisterHotKey(None, 1, mods, 0x54).is_err() {
            return;
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if msg.message == WM_HOTKEY && msg.wParam.0 == 1 && enabled.load(Ordering::Relaxed) {
                crate::toggle_main_window(&app);
            }
        }
        let _ = UnregisterHotKey(None, 1);
    });
}

#[cfg(not(windows))]
pub fn start_global_hotkey_listener(
    _app: tauri::AppHandle,
    _enabled: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
}

#[cfg(not(windows))]
pub fn collect_ram_stats() -> RamStats {
    RamStats {
        root_private_mb: 0.0,
        total_private_mb: 0.0,
        total_working_set_mb: 0.0,
        engine_shared_mb: 0.0,
        system_ram_gb: 0.0,
        system_ram_pct: 0.0,
        process_count: 1,
        level: "ok".into(),
        service_ram: Vec::new(),
    }
}

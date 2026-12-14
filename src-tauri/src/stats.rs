use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RamStats {
    pub root_private_mb: f64,
    pub total_private_mb: f64,
    pub total_working_set_mb: f64,
    pub process_count: usize,
    pub level: String, // "ok" | "warn" | "high"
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
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    let (root_pid, tree_pids) = collect_tree_pids();

    let mut root_priv_bytes = 0u64;
    let mut total_priv_bytes = 0u64;
    let mut total_ws_bytes = 0u64;

    for &pid in &tree_pids {
        unsafe {
            if let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                let mut pmc = PROCESS_MEMORY_COUNTERS_EX::default();
                let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
                if K32GetProcessMemoryInfo(handle, &mut pmc as *mut _ as *mut _, size).as_bool() {
                    let priv_b = pmc.PrivateUsage as u64;
                    let ws_b = pmc.WorkingSetSize as u64;
                    total_priv_bytes = total_priv_bytes.saturating_add(priv_b);
                    total_ws_bytes = total_ws_bytes.saturating_add(ws_b);
                    if pid == root_pid {
                        root_priv_bytes = priv_b;
                    }
                }
                let _ = CloseHandle(handle);
            }
        }
    }

    let to_mb = |b: u64| ((b as f64 / (1024.0 * 1024.0)) * 10.0).round() / 10.0;
    let total_private_mb = to_mb(total_priv_bytes);
    let level = if total_private_mb >= 1800.0 {
        "high"
    } else if total_private_mb >= 1000.0 {
        "warn"
    } else {
        "ok"
    }
    .to_string();

    RamStats {
        root_private_mb: to_mb(root_priv_bytes),
        total_private_mb,
        total_working_set_mb: to_mb(total_ws_bytes),
        process_count: tree_pids.len(),
        level,
    }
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

#[cfg(not(windows))]
pub fn collect_ram_stats() -> RamStats {
    RamStats {
        root_private_mb: 0.0,
        total_private_mb: 0.0,
        total_working_set_mb: 0.0,
        process_count: 1,
        level: "ok".into(),
    }
}

//! Processor, memory, disks, network traffic. Read only while something shows them.
use std::time::Instant;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::NetworkManagement::IpHelper::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::Threading::*;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Disk {
    pub letter: char,
    pub label: String,
    pub free: u64,
    pub total: u64,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Stats {
    /// 0–1.
    pub cpu: f32,
    /// 0–1 live 3D GPU engine utilization.
    pub gpu: f32,
    pub gpu_name: String,
    pub vram_used: u64,
    pub vram_total: u64,
    pub mem_used: u64,
    pub mem_total: u64,
    pub disks: Vec<Disk>,
    /// Bytes per second.
    pub down: f64,
    pub up: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Process {
    pub exe: String,
    pub cpu: f32,
    pub memory: u64,
}

#[derive(Default)]
pub struct Sampler {
    cpu: (u64, u64),
    gpu: GpuSampler,
    net: Option<(u64, u64, Instant)>,
    per_process: std::collections::HashMap<u32, u64>,
    process_total: u64,
}

fn ft(t: FILETIME) -> u64 {
    (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64
}
fn cpu_times() -> (u64, u64) {
    let (mut i, mut k, mut u) = Default::default();
    unsafe {
        let _ = GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u));
    }
    // Kernel time includes idle time.
    (ft(i), ft(k) + ft(u))
}

impl Sampler {
    pub fn sample(&mut self) -> Stats {
        self.sample_with_gpu(false)
    }

    pub fn sample_with_gpu(&mut self, with_gpu: bool) -> Stats {
        let (idle, total) = cpu_times();
        let (di, dt) = (idle.saturating_sub(self.cpu.0), total.saturating_sub(self.cpu.1));
        let first = self.cpu.1 == 0;
        self.cpu = (idle, total);
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        unsafe {
            let _ = GlobalMemoryStatusEx(&mut m);
        }
        let (rx, tx) = traffic();
        let now = Instant::now();
        let (mut down, mut up) = (0.0, 0.0);
        if let Some((r0, t0, at)) = self.net {
            let s = (now - at).as_secs_f64().max(0.001);
            (down, up) = (rx.saturating_sub(r0) as f64 / s, tx.saturating_sub(t0) as f64 / s);
        }
        self.net = Some((rx, tx, now));
        let (gpu, gpu_name, vram_used, vram_total) = if with_gpu { self.gpu.sample() } else { (0.0, String::new(), 0, 0) };
        Stats {
            cpu: if first || dt == 0 { 0.0 } else { 1.0 - di as f32 / dt as f32 },
            gpu,
            gpu_name,
            vram_used,
            vram_total,
            mem_used: m.ullTotalPhys - m.ullAvailPhys,
            mem_total: m.ullTotalPhys,
            disks: disks(),
            down,
            up,
        }
    }

    /// The hungriest programs, processes of one program added together.
    pub fn top(&mut self, n: usize, by_memory: bool) -> Vec<Process> {
        let mut out: Vec<Process> = vec![];
        let mut seen = std::collections::HashMap::new();
        let (_, total) = cpu_times();
        let dt = total.saturating_sub(self.process_total).max(1);
        unsafe {
            let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(s, &mut e).is_ok();
            while more {
                let pid = e.th32ProcessID;
                if let Some(p) = (pid > 4).then(|| OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()).flatten() {
                    let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
                    let _ = GetProcessMemoryInfo(p, &mut c as *mut _ as _, size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32);
                    let (mut a, mut b, mut k, mut u) = Default::default();
                    let _ = GetProcessTimes(p, &mut a, &mut b, &mut k, &mut u);
                    let (mut buf, mut len) = ([0u16; 1024], 1024u32);
                    let exe = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).map(|_| String::from_utf16_lossy(&buf[..len as usize])).unwrap_or_default();
                    let _ = CloseHandle(p);
                    let used = ft(k) + ft(u);
                    let cpu = self.per_process.get(&pid).map_or(0.0, |old| used.saturating_sub(*old) as f32 / dt as f32);
                    seen.insert(pid, used);
                    if !exe.is_empty() {
                        match out.iter_mut().find(|o| o.exe == exe) {
                            Some(o) => {
                                o.cpu += cpu;
                                o.memory += c.PrivateUsage as u64;
                            }
                            None => out.push(Process { exe, cpu, memory: c.PrivateUsage as u64 }),
                        }
                    }
                }
                more = Process32NextW(s, &mut e).is_ok();
            }
            let _ = CloseHandle(s);
        }
        self.per_process = seen;
        self.process_total = total;
        if by_memory {
            out.sort_by_key(|p| std::cmp::Reverse(p.memory));
        } else {
            out.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then(b.memory.cmp(&a.memory)));
        }
        out.truncate(n);
        out
    }
}

fn traffic() -> (u64, u64) {
    unsafe {
        // Only the interface that leads to the internet; virtual ones would count twice.
        let mut i = 0u32;
        if GetBestInterface(u32::from_le_bytes([1, 1, 1, 1]), &mut i) != 0 {
            return (0, 0);
        }
        let mut row = MIB_IF_ROW2 { InterfaceIndex: i, ..Default::default() };
        if GetIfEntry2(&mut row).is_err() {
            return (0, 0);
        }
        (row.InOctets, row.OutOctets)
    }
}

pub fn disks() -> Vec<Disk> {
    const FIXED: u32 = 3;
    let mask = unsafe { GetLogicalDrives() };
    (0..26u32)
        .filter(|i| mask & (1 << i) != 0)
        .filter_map(|i| unsafe {
            let letter = (b'A' + i as u8) as char;
            let root = HSTRING::from(format!("{letter}:\\"));
            if GetDriveTypeW(&root) != FIXED {
                return None;
            }
            let (mut free, mut total) = (0u64, 0u64);
            GetDiskFreeSpaceExW(&root, Some(&mut free), Some(&mut total), None).ok()?;
            let mut b = [0u16; 64];
            let _ = GetVolumeInformationW(&root, Some(&mut b), None, None, None, None);
            (total > 0).then(|| Disk { letter, label: crate::util::text(&b), free, total })
        })
        .collect()
}

// --- Live GPU utilization & VRAM via DXGI + dynamically loaded pdh.dll (zero extra Cargo deps) ---

const PDH_FMT_DOUBLE: u32 = 0x0000_0200;
const PDH_FMT_LARGE: u32 = 0x0000_0400;
const PDH_MORE_DATA: u32 = 0x8000_07D2;
const PDH_CSTATUS_VALID_DATA: u32 = 0;
const PDH_CSTATUS_NEW_DATA: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
union PdhVal {
    double: f64,
    large: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PdhCounterValue {
    status: u32,
    _pad: u32,
    value: PdhVal,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PdhCounterItemW {
    name: *mut u16,
    value: PdhCounterValue,
}

type PdhOpenQueryFn = unsafe extern "system" fn(*const u16, usize, *mut isize) -> u32;
type PdhAddCounterFn = unsafe extern "system" fn(isize, *const u16, usize, *mut isize) -> u32;
type PdhCollectFn = unsafe extern "system" fn(isize) -> u32;
type PdhGetArrayFn = unsafe extern "system" fn(isize, u32, *mut u32, *mut u32, *mut PdhCounterItemW) -> u32;
type PdhCloseQueryFn = unsafe extern "system" fn(isize) -> u32;

struct PdhApi {
    module: HMODULE,
    query: isize,
    util_counter: isize,
    vram_counter: isize,
    collect: PdhCollectFn,
    get_array: PdhGetArrayFn,
    close: PdhCloseQueryFn,
    primed: bool,
    aligned: Vec<u64>,
}

// PDH query handles are only owned & accessed by the single background `stats` thread.
unsafe impl Send for PdhApi {}

impl Drop for PdhApi {
    fn drop(&mut self) {
        unsafe {
            if self.query != 0 {
                (self.close)(self.query);
            }
            if !self.module.is_invalid() {
                let _ = FreeLibrary(self.module);
            }
        }
    }
}

impl PdhApi {
    unsafe fn open() -> Option<Self> {
        let module = LoadLibraryW(w!("pdh.dll")).ok()?;
        let load = |name: &PCSTR| -> Option<*const ()> {
            let p = GetProcAddress(module, *name)?;
            Some(p as *const ())
        };
        let Some((open_p, add_p, collect_p, arr_p, close_p)) = load(&s!("PdhOpenQueryW"))
            .and_then(|a| Some((a, load(&s!("PdhAddEnglishCounterW"))?, load(&s!("PdhCollectQueryData"))?, load(&s!("PdhGetFormattedCounterArrayW"))?, load(&s!("PdhCloseQuery"))?)))
        else {
            let _ = FreeLibrary(module);
            return None;
        };
        let open: PdhOpenQueryFn = std::mem::transmute(open_p);
        let add: PdhAddCounterFn = std::mem::transmute(add_p);
        let collect: PdhCollectFn = std::mem::transmute(collect_p);
        let get_array: PdhGetArrayFn = std::mem::transmute(arr_p);
        let close: PdhCloseQueryFn = std::mem::transmute(close_p);

        let mut query = 0isize;
        if open(std::ptr::null(), 0, &mut query) != 0 || query == 0 {
            let _ = FreeLibrary(module);
            return None;
        }
        // Match all GPU engines (3D, Compute, Copy, VideoDecode, VideoProcessing, Graphics) like Task Manager.
        let mut util_counter = 0isize;
        let util_path = HSTRING::from(r"\GPU Engine(*)\Utilization Percentage");
        if add(query, util_path.as_ptr(), 0, &mut util_counter) != 0 {
            close(query);
            let _ = FreeLibrary(module);
            return None;
        }
        let mut vram_counter = 0isize;
        let vram_path = HSTRING::from(r"\GPU Adapter Memory(*)\Dedicated Usage");
        if add(query, vram_path.as_ptr(), 0, &mut vram_counter) != 0 {
            vram_counter = 0;
        }
        let mut api = Self { module, query, util_counter, vram_counter, collect, get_array, close, primed: false, aligned: Vec::new() };
        // Rate counters require a baseline collection before yielding deltas.
        if (api.collect)(api.query) == 0 {
            api.primed = true;
        }
        Some(api)
    }

    fn read_named_items(&mut self, counter: isize, fmt: u32) -> Option<Vec<(String, f64)>> {
        if counter == 0 {
            return None;
        }
        let (mut bytes, mut count) = (0u32, 0u32);
        let st = unsafe { (self.get_array)(counter, fmt, &mut bytes, &mut count, std::ptr::null_mut()) };
        if st != PDH_MORE_DATA || bytes == 0 || bytes > 16 * 1024 * 1024 {
            return None;
        }
        let needed_u64 = (bytes as usize).div_ceil(8);
        if self.aligned.len() < needed_u64 {
            self.aligned.resize(needed_u64, 0);
        }
        let st = unsafe { (self.get_array)(counter, fmt, &mut bytes, &mut count, self.aligned.as_mut_ptr() as *mut PdhCounterItemW) };
        if st != 0 || count == 0 {
            return None;
        }
        let buf_start = self.aligned.as_ptr() as usize;
        let buf_end = buf_start + self.aligned.len() * 8;
        let item_size = size_of::<PdhCounterItemW>();
        let max_items = (self.aligned.len() * 8) / item_size;
        let safe_count = (count as usize).min(max_items);
        let items = unsafe { std::slice::from_raw_parts(self.aligned.as_ptr() as *const PdhCounterItemW, safe_count) };
        let mut out = Vec::with_capacity(safe_count);
        for it in items {
            if !matches!(it.value.status, PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA) {
                continue;
            }
            let v = unsafe {
                if fmt == PDH_FMT_DOUBLE {
                    it.value.value.double
                } else {
                    it.value.value.large as f64
                }
            };
            if !v.is_finite() || v <= 0.0 {
                continue;
            }
            let p = it.name as usize;
            let name = if p >= buf_start && p + 2 <= buf_end && (p - buf_start) % 2 == 0 {
                let max_u16 = (buf_end - p) / 2;
                let mut len = 0usize;
                unsafe {
                    while len < max_u16 && *it.name.add(len) != 0 {
                        len += 1;
                    }
                    String::from_utf16_lossy(std::slice::from_raw_parts(it.name, len))
                }
            } else {
                String::new()
            };
            out.push((name, v));
        }
        Some(out)
    }

    fn sample(&mut self) -> (f32, u64) {
        if unsafe { (self.collect)(self.query) } != 0 {
            return (0.0, 0);
        }
        if !self.primed {
            self.primed = true;
            return (0.0, 0);
        }
        let util = self.read_named_items(self.util_counter, PDH_FMT_DOUBLE).map(|v| aggregate_gpu_engines(&v)).unwrap_or(0.0);
        let vram = self.read_named_items(self.vram_counter, PDH_FMT_LARGE).map(|v| aggregate_gpu_vram(&v)).unwrap_or(0);
        (util, vram)
    }
}

/// Extract `(adapter_luid, engine_type)` from a PDH GPU Engine instance name.
fn engine_key(name: &str) -> (&str, &str) {
    let luid = name.find("luid_").map(|i| &name[i..]).and_then(|s| s.split("_phys_").next()).unwrap_or("");
    let eng = name.find("engtype_").map(|i| &name[i..]).unwrap_or("other");
    (luid, eng)
}

/// Sum GPU engine utilization per `(adapter, engtype)` and take the busiest engine (matches Task Manager).
pub fn aggregate_gpu_engines(items: &[(String, f64)]) -> f32 {
    let mut totals: std::collections::HashMap<(&str, &str), f64> = std::collections::HashMap::new();
    for (name, val) in items {
        if val.is_finite() && *val > 0.0 {
            *totals.entry(engine_key(name)).or_default() += *val;
        }
    }
    let peak = totals.into_values().fold(0.0f64, f64::max);
    (peak / 100.0).clamp(0.0, 1.0) as f32
}

/// Sum dedicated VRAM usage per adapter LUID and take the largest (avoids double-counting dual GPUs).
pub fn aggregate_gpu_vram(items: &[(String, f64)]) -> u64 {
    let mut totals: std::collections::HashMap<&str, f64> = std::collections::HashMap::new();
    for (name, val) in items {
        if val.is_finite() && *val > 0.0 {
            let luid = name.find("luid_").map(|i| &name[i..]).and_then(|s| s.split("_phys_").next()).unwrap_or("");
            *totals.entry(luid).or_default() += *val;
        }
    }
    totals.into_values().fold(0.0f64, f64::max).max(0.0) as u64
}

/// Aggregate per-engine 3D GPU utilization percentages into a normalized `0.0..=1.0` ratio.
pub fn aggregate_gpu_util(values: &[f64]) -> f32 {
    let sum: f64 = values.iter().copied().filter(|v| v.is_finite() && *v > 0.0).sum();
    (sum / 100.0).clamp(0.0, 1.0) as f32
}

/// Discover the primary hardware GPU adapter name and dedicated VRAM total via DXGI.
fn primary_gpu() -> (String, u64) {
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else { return (String::new(), 0) };
        let mut best: (String, u64) = (String::new(), 0);
        let mut i = 0u32;
        while let Ok(adapter) = factory.EnumAdapters1(i) {
            i += 1;
            let Ok(desc) = adapter.GetDesc1() else { continue };
            if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            let vram = desc.DedicatedVideoMemory as u64;
            let name = crate::util::text(&desc.Description);
            if best.0.is_empty() || vram > best.1 {
                best = (name, vram);
            }
        }
        best
    }
}

#[derive(Default)]
struct GpuSampler {
    checked: bool,
    name: String,
    vram_total: u64,
    pdh: Option<PdhApi>,
}

impl GpuSampler {
    fn sample(&mut self) -> (f32, String, u64, u64) {
        if !self.checked {
            self.checked = true;
            let (name, total) = primary_gpu();
            self.name = name;
            self.vram_total = total;
            self.pdh = unsafe { PdhApi::open() };
        }
        let (util, used) = self.pdh.as_mut().map_or((0.0, 0), PdhApi::sample);
        let clamped_used = if self.vram_total > 0 { used.min(self.vram_total) } else { used };
        (util, self.name.clone(), clamped_used, self.vram_total)
    }
}

#[cfg(test)]
mod tests {
    use super::{aggregate_gpu_engines, aggregate_gpu_util, aggregate_gpu_vram};

    #[test]
    fn gpu_util_aggregation_clamps_and_ignores_invalid() {
        assert_eq!(aggregate_gpu_util(&[]), 0.0);
        assert_eq!(aggregate_gpu_util(&[f64::NAN, -5.0, 22.5, 17.5]), 0.4);
        assert_eq!(aggregate_gpu_util(&[80.0, 65.0]), 1.0);
        assert_eq!(aggregate_gpu_util(&[f64::INFINITY]), 0.0);
    }

    #[test]
    fn gpu_engines_take_busiest_type_per_adapter() {
        let items = vec![
            ("pid_1_luid_0x0_0x1_phys_0_eng_0_engtype_3D".into(), 20.0),
            ("pid_2_luid_0x0_0x1_phys_0_eng_0_engtype_3D".into(), 25.0),
            ("pid_3_luid_0x0_0x1_phys_0_eng_1_engtype_VideoDecode".into(), 60.0),
            ("pid_4_luid_0x0_0x2_phys_0_eng_0_engtype_3D".into(), 15.0),
            ("bad".into(), f64::NAN),
        ];
        assert_eq!(aggregate_gpu_engines(&items), 0.6);
        assert_eq!(aggregate_gpu_vram(&[("luid_0x0_0x1_phys_0".into(), 100.0), ("luid_0x0_0x2_phys_0".into(), 400.0)]), 400);
    }
}

//! Processor, memory and disk use.

use std::{ffi::CString, fs, os::unix::ffi::OsStrExt, path::Path};

/// Processor time counters since boot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuTimes {
    busy: u64,
    total: u64,
}

impl CpuTimes {
    pub fn read() -> Option<Self> {
        Self::parse(&fs::read_to_string("/proc/stat").ok()?)
    }

    fn parse(stat: &str) -> Option<Self> {
        let line = stat.lines().find_map(|line| line.strip_prefix("cpu "))?;
        // user nice system idle iowait irq softirq steal; guest time is
        // already counted in user.
        let times: Vec<u64> = line.split_whitespace().take(8).filter_map(|n| n.parse().ok()).collect();
        let total: u64 = times.iter().sum();
        let idle = times.get(3)? + times.get(4).unwrap_or(&0);
        Some(Self { busy: total - idle, total })
    }

    /// Percentage of time spent busy since `earlier`.
    pub fn percent_since(&self, earlier: &Self) -> u32 {
        let total = self.total.saturating_sub(earlier.total);
        if total == 0 {
            return 0;
        }
        let busy = self.busy.saturating_sub(earlier.busy).min(total);
        ((busy * 100 + total / 2) / total) as u32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Memory {
    pub total_kib: u64,
    pub used_kib: u64,
}

impl Memory {
    pub fn read() -> Option<Self> {
        Self::parse(&fs::read_to_string("/proc/meminfo").ok()?)
    }

    fn parse(meminfo: &str) -> Option<Self> {
        let field = |name: &str| -> Option<u64> {
            let line = meminfo.lines().find_map(|line| line.strip_prefix(name))?;
            line.split_whitespace().next()?.parse().ok()
        };
        let total_kib = field("MemTotal:")?;
        let used_kib = total_kib.saturating_sub(field("MemAvailable:")?);
        Some(Self { total_kib, used_kib })
    }

    pub fn percent(&self) -> u32 {
        (self.used_kib * 100).checked_div(self.total_kib).unwrap_or(0) as u32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Disk {
    pub used_bytes: u64,
    /// What ordinary programs can still write.
    pub free_bytes: u64,
}

impl Disk {
    /// The file system holding `path`.
    pub fn read(path: &Path) -> Option<Self> {
        let path = CString::new(path.as_os_str().as_bytes()).ok()?;
        // SAFETY: `statvfs` only writes into the struct it is given.
        let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statvfs(path.as_ptr(), &mut stats) } != 0 {
            return None;
        }
        let bytes = |blocks: u64| blocks.saturating_mul(stats.f_frsize as u64);
        Some(Self {
            used_bytes: bytes((stats.f_blocks as u64).saturating_sub(stats.f_bfree as u64)),
            free_bytes: bytes(stats.f_bavail as u64),
        })
    }

    /// Counted like `df`: blocks reserved for root are not part of the total.
    pub fn percent(&self) -> u32 {
        let total = self.used_bytes + self.free_bytes;
        (self.used_bytes * 100).div_ceil(total.max(1)) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_processor_use_between_readings() {
        let first = CpuTimes::parse("cpu  100 0 100 700 100 0 0 0 50 0\ncpu0 1 2 3 4\n").unwrap();
        let second = CpuTimes::parse("cpu  150 0 150 800 100 0 0 0 50 0\n").unwrap();
        assert_eq!(second.percent_since(&first), 50);
        assert_eq!(second.percent_since(&second), 0);
    }

    #[test]
    fn reads_disk_use() {
        assert_eq!(Disk { used_bytes: 61, free_bytes: 39 }.percent(), 61);
        assert!(Disk::read(Path::new("/")).is_some_and(|disk| disk.percent() <= 100));
    }

    #[test]
    fn counts_available_memory_as_free() {
        let memory = Memory::parse("MemTotal: 1000 kB\nMemFree: 10 kB\nMemAvailable: 600 kB\n").unwrap();
        assert_eq!((memory.used_kib, memory.percent()), (400, 40));
    }
}

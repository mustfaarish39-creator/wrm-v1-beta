//! Visual Task & Resource Manager backend (CPU/RAM sparklines, sortable process table, End Task).

use sysinfo::{Pid, ProcessesToUpdate, System};

#[derive(Debug, Clone)]
pub struct ProcessSnapshot {
    pub pid: u32,
    pub name: String,
    pub memory_mb: f64,
    pub cpu_percent: f32,
    pub exe_path: String,
}

pub fn sample_processes(sys: &mut System) -> Vec<ProcessSnapshot> {
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let mut rows: Vec<ProcessSnapshot> = sys
        .processes()
        .iter()
        .map(|(pid, proc_)| ProcessSnapshot {
            pid: pid.as_u32(),
            name: proc_.name().to_string_lossy().to_string(),
            memory_mb: (proc_.memory() as f64) / (1024.0 * 1024.0),
            cpu_percent: proc_.cpu_usage(),
            exe_path: proc_.exe().map(|p| p.display().to_string()).unwrap_or_default(),
        })
        .collect();
    rows.sort_by(|a, b| b.memory_mb.partial_cmp(&a.memory_mb).unwrap_or(std::cmp::Ordering::Equal));
    rows
}

pub fn end_task(pid: u32) -> bool {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    if let Some(p) = sys.process(Pid::from_u32(pid)) {
        p.kill()
    } else {
        false
    }
}

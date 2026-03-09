use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::Notify;

/// RunningProcesses: task_id -> HashMap<step_id, pid>
pub type RunningProcesses = Arc<Mutex<HashMap<String, HashMap<String, u32>>>>;

/// PendingApprovals: step_id -> Arc<Notify>
pub type PendingApprovals = Arc<Mutex<HashMap<String, Arc<Notify>>>>;

pub fn new_running_processes() -> RunningProcesses {
    Arc::new(Mutex::new(HashMap::new()))
}

pub fn new_pending_approvals() -> PendingApprovals {
    Arc::new(Mutex::new(HashMap::new()))
}

/// Kill all processes for a given task
pub fn kill_task_processes(processes: &RunningProcesses, task_id: &str) {
    if let Ok(mut map) = processes.lock() {
        if let Some(step_processes) = map.remove(task_id) {
            for (_step_id, pid) in step_processes {
                if pid > 0 {
                    #[cfg(unix)]
                    {
                        use std::process::Command;
                        let _ = Command::new("kill").arg(pid.to_string()).status();
                    }
                    #[cfg(windows)]
                    {
                        use std::process::Command;
                        let _ = Command::new("taskkill")
                            .args(["/PID", &pid.to_string(), "/F"])
                            .status();
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_running_processes() {
        let rp = new_running_processes();
        let map = rp.lock().unwrap();
        assert!(map.is_empty());
    }

    #[test]
    fn test_new_pending_approvals() {
        let pa = new_pending_approvals();
        let map = pa.lock().unwrap();
        assert!(map.is_empty());
    }

    #[test]
    fn test_kill_task_processes_empty() {
        let rp = new_running_processes();
        // Should not panic on empty map
        kill_task_processes(&rp, "nonexistent");
        assert!(rp.lock().unwrap().is_empty());
    }

    #[test]
    fn test_kill_task_processes_removes_entry() {
        let rp = new_running_processes();
        {
            let mut map = rp.lock().unwrap();
            let mut step_map = HashMap::new();
            // Use PID 0 so we don't actually kill anything
            step_map.insert("step1".to_string(), 0u32);
            map.insert("task1".to_string(), step_map);
        }
        kill_task_processes(&rp, "task1");
        assert!(rp.lock().unwrap().get("task1").is_none());
    }
}

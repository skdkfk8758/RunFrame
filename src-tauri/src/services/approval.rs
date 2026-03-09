use std::sync::Arc;
use tokio::sync::Notify;
use crate::services::process_manager::PendingApprovals;

pub struct ApprovalService;

impl ApprovalService {
    /// Wait for approval or rejection on a step.
    /// The caller should check the step status in DB after this returns
    /// to determine if it was approved (Done) or rejected (Failed).
    pub async fn wait_for_approval(pending: &PendingApprovals, step_id: &str) {
        let notify = Arc::new(Notify::new());

        // Register in pending approvals map
        {
            let mut map = pending.lock().unwrap();
            map.insert(step_id.to_string(), notify.clone());
        }

        // Wait for notification (from approve_step or reject_step)
        notify.notified().await;

        // Clean up
        {
            let mut map = pending.lock().unwrap();
            map.remove(step_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::process_manager::new_pending_approvals;

    #[tokio::test]
    async fn test_wait_and_notify() {
        let pending = new_pending_approvals();
        let step_id = "test-step-1";
        let pending_clone = pending.clone();
        let step_id_owned = step_id.to_string();

        // Spawn waiter
        let handle = tokio::spawn(async move {
            ApprovalService::wait_for_approval(&pending_clone, &step_id_owned).await;
        });

        // Give the waiter time to register
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;

        // Verify it's registered
        {
            let map = pending.lock().unwrap();
            assert!(map.contains_key(step_id));
        }

        // Notify (simulating approve_step)
        {
            let map = pending.lock().unwrap();
            if let Some(notify) = map.get(step_id) {
                notify.notify_one();
            }
        }

        // Wait for the waiter to finish
        handle.await.unwrap();

        // Verify cleanup
        {
            let map = pending.lock().unwrap();
            assert!(!map.contains_key(step_id));
        }
    }
}

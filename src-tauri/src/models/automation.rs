use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::step::WorkflowStep;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Automation {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub steps: Vec<WorkflowStep>,
    pub variables: Vec<AutomationVariable>,
    pub target_apps: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub run_count: u32,
    pub last_run_at: Option<DateTime<Utc>>,
}

impl Automation {
    pub fn new(name: String, steps: Vec<WorkflowStep>, target_apps: Vec<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            description: None,
            steps,
            variables: Vec::new(),
            target_apps,
            created_at: now,
            updated_at: now,
            run_count: 0,
            last_run_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomationVariable {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub default_value: Option<String>,
    pub step_indices: Vec<usize>,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunRecord {
    pub id: String,
    pub automation_id: String,
    pub automation_name: String,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub status: RunStatus,
    pub failed_step: Option<usize>,
    pub error_message: Option<String>,
    pub variables_used: serde_json::Value,
}

impl RunRecord {
    pub fn new(automation_id: &str, automation_name: &str) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            automation_id: automation_id.to_string(),
            automation_name: automation_name.to_string(),
            started_at: Utc::now(),
            completed_at: None,
            status: RunStatus::Running,
            failed_step: None,
            error_message: None,
            variables_used: serde_json::Value::Object(serde_json::Map::new()),
        }
    }

    pub fn complete(&mut self) {
        self.status = RunStatus::Success;
        self.completed_at = Some(Utc::now());
    }

    pub fn fail(&mut self, step: usize, error: String) {
        self.status = RunStatus::Failed;
        self.failed_step = Some(step);
        self.error_message = Some(error);
        self.completed_at = Some(Utc::now());
    }

    pub fn cancel(&mut self, step: usize) {
        self.status = RunStatus::Cancelled;
        self.failed_step = Some(step);
        self.completed_at = Some(Utc::now());
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum RunStatus {
    Running,
    Paused,
    Success,
    Failed,
    Cancelled,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_record_new_has_running_status() {
        let run = RunRecord::new("auto-1", "Test Automation");
        assert_eq!(run.status, RunStatus::Running);
        assert!(run.completed_at.is_none());
        assert!(run.failed_step.is_none());
        assert!(run.error_message.is_none());
    }

    #[test]
    fn run_record_complete_sets_success() {
        let mut run = RunRecord::new("auto-1", "Test");
        run.complete();
        assert_eq!(run.status, RunStatus::Success);
        assert!(run.completed_at.is_some());
        assert!(run.failed_step.is_none());
        assert!(run.error_message.is_none());
    }

    #[test]
    fn run_record_fail_sets_failed_with_details() {
        let mut run = RunRecord::new("auto-1", "Test");
        run.fail(3, "click target not found".into());
        assert_eq!(run.status, RunStatus::Failed);
        assert_eq!(run.failed_step, Some(3));
        assert_eq!(run.error_message.as_deref(), Some("click target not found"));
        assert!(run.completed_at.is_some());
    }

    #[test]
    fn run_record_cancel_sets_cancelled_without_error_message() {
        let mut run = RunRecord::new("auto-1", "Test");
        run.cancel(2);
        assert_eq!(run.status, RunStatus::Cancelled);
        assert_eq!(run.failed_step, Some(2));
        assert!(run.error_message.is_none());
        assert!(run.completed_at.is_some());
    }

    #[test]
    fn run_status_serde_roundtrip() {
        for status in [
            RunStatus::Running,
            RunStatus::Paused,
            RunStatus::Success,
            RunStatus::Failed,
            RunStatus::Cancelled,
        ] {
            let json = serde_json::to_string(&status).unwrap();
            let decoded: RunStatus = serde_json::from_str(&json).unwrap();
            assert_eq!(decoded, status);
        }
    }
}

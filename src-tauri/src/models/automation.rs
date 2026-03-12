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

impl AutomationVariable {
    pub fn new(name: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            description: None,
            default_value: None,
            step_indices: Vec::new(),
        }
    }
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

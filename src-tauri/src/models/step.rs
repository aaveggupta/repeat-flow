use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowStep {
    pub index: usize,
    pub action: StepAction,
    pub description: String,
    pub target_app: String,
    pub target_element: Option<ElementSelector>,
    pub is_critical: bool,
    pub is_variable: bool,
    pub variable_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum StepAction {
    Click {
        x: f64,
        y: f64,
    },
    DoubleClick {
        x: f64,
        y: f64,
    },
    RightClick {
        x: f64,
        y: f64,
    },
    Type {
        text: String,
    },
    KeyCombo {
        keys: Vec<String>,
    },
    Scroll {
        dx: f64,
        dy: f64,
    },
    FocusWindow {
        window_title: String,
    },
    Wait {
        milliseconds: u64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementSelector {
    pub role: Option<String>,
    pub title: Option<String>,
    pub label: Option<String>,
    pub identifier: Option<String>,
    pub hierarchy: Vec<String>,
    pub fallback_coordinates: Option<(f64, f64)>,
}


use std::sync::Arc;

use crate::error::AppResult;
use crate::models::event::CapturedEvent;
use crate::models::step::{ElementSelector, StepAction, WorkflowStep};
use crate::storage::db::Database;

use super::sequence::{compute_similarity, find_variable_positions, NormalizedAction};

const MIN_SEQUENCE_LENGTH: usize = 3;
const SIMILARITY_THRESHOLD: f64 = 0.7;
const MIN_REPETITIONS: usize = 2;

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectionResult {
    pub is_repetitive: bool,
    pub confidence: f64,
    pub repetition_count: usize,
    pub suggested_steps: Vec<WorkflowStep>,
    pub variable_indices: Vec<usize>,
}

pub struct PatternAnalyzer {
    db: Arc<Database>,
}

impl PatternAnalyzer {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    pub fn analyze_session(&self, session_id: &str) -> AppResult<DetectionResult> {
        let events = self.db.get_session_events(session_id)?;

        if events.len() < MIN_SEQUENCE_LENGTH * MIN_REPETITIONS {
            return Ok(DetectionResult {
                is_repetitive: false,
                confidence: 0.0,
                repetition_count: 0,
                suggested_steps: Vec::new(),
                variable_indices: Vec::new(),
            });
        }

        let sequences = self.segment_into_runs(&events);

        if sequences.len() < MIN_REPETITIONS {
            return Ok(DetectionResult {
                is_repetitive: false,
                confidence: 0.0,
                repetition_count: 0,
                suggested_steps: Vec::new(),
                variable_indices: Vec::new(),
            });
        }

        let normalized: Vec<Vec<NormalizedAction>> = sequences
            .iter()
            .map(|seq| seq.iter().map(|e| NormalizedAction::from_event(e)).collect())
            .collect();

        // Compare consecutive pairs
        let mut similarities = Vec::new();
        for i in 0..normalized.len() - 1 {
            let sim = compute_similarity(&normalized[i], &normalized[i + 1]);
            similarities.push(sim);
        }

        let avg_similarity = if similarities.is_empty() {
            0.0
        } else {
            similarities.iter().sum::<f64>() / similarities.len() as f64
        };

        let is_repetitive = avg_similarity >= SIMILARITY_THRESHOLD && sequences.len() >= MIN_REPETITIONS;

        let suggested_steps = if is_repetitive {
            self.generate_steps(&sequences[0])
        } else {
            Vec::new()
        };

        let variable_indices = if is_repetitive {
            find_variable_positions(&normalized)
        } else {
            Vec::new()
        };

        Ok(DetectionResult {
            is_repetitive,
            confidence: avg_similarity,
            repetition_count: sequences.len(),
            suggested_steps,
            variable_indices,
        })
    }

    fn segment_into_runs<'a>(&self, events: &'a [CapturedEvent]) -> Vec<Vec<&'a CapturedEvent>> {
        let mut runs: Vec<Vec<&CapturedEvent>> = Vec::new();
        let mut current_run: Vec<&CapturedEvent> = Vec::new();

        for (i, event) in events.iter().enumerate() {
            if i > 0 {
                let time_gap = event
                    .timestamp
                    .signed_duration_since(events[i - 1].timestamp)
                    .num_seconds();

                // A gap of >10 seconds suggests a new run
                if time_gap > 10 {
                    if current_run.len() >= MIN_SEQUENCE_LENGTH {
                        runs.push(current_run);
                    }
                    current_run = Vec::new();
                }
            }
            current_run.push(event);
        }

        if current_run.len() >= MIN_SEQUENCE_LENGTH {
            runs.push(current_run);
        }

        runs
    }

    fn generate_steps(&self, events: &[&CapturedEvent]) -> Vec<WorkflowStep> {
        events
            .iter()
            .enumerate()
            .map(|(i, event)| {
                let action = match &event.event_type {
                    crate::models::event::EventType::MouseClick => {
                        let (x, y) = event
                            .coordinates
                            .as_ref()
                            .map(|c| (c.x, c.y))
                            .unwrap_or((0.0, 0.0));
                        StepAction::Click { x, y }
                    }
                    crate::models::event::EventType::MouseDoubleClick => {
                        let (x, y) = event
                            .coordinates
                            .as_ref()
                            .map(|c| (c.x, c.y))
                            .unwrap_or((0.0, 0.0));
                        StepAction::DoubleClick { x, y }
                    }
                    crate::models::event::EventType::MouseRightClick => {
                        let (x, y) = event
                            .coordinates
                            .as_ref()
                            .map(|c| (c.x, c.y))
                            .unwrap_or((0.0, 0.0));
                        StepAction::RightClick { x, y }
                    }
                    crate::models::event::EventType::KeyPress => StepAction::Type {
                        text: event.value.clone().unwrap_or_default(),
                    },
                    crate::models::event::EventType::KeyCombo => StepAction::KeyCombo {
                        keys: event
                            .value
                            .as_ref()
                            .map(|v| vec![v.clone()])
                            .unwrap_or_default(),
                    },
                    crate::models::event::EventType::TextInput => StepAction::Type {
                        text: event.value.clone().unwrap_or_default(),
                    },
                    crate::models::event::EventType::Scroll => StepAction::Scroll {
                        dx: 0.0,
                        dy: 0.0,
                    },
                    crate::models::event::EventType::WindowFocus => StepAction::FocusWindow {
                        window_title: event.window_title.clone(),
                    },
                    _ => StepAction::Wait { milliseconds: 100 },
                };

                let description = format_step_description(event);

                let target_element = event.target.as_ref().map(|t| ElementSelector {
                    role: t.role.clone(),
                    title: t.title.clone(),
                    label: t.label.clone(),
                    identifier: t.identifier.clone(),
                    hierarchy: t.hierarchy.clone(),
                    fallback_coordinates: event.coordinates.as_ref().map(|c| (c.x, c.y)),
                });

                let is_critical = is_critical_action(event);

                WorkflowStep {
                    index: i,
                    action,
                    description,
                    target_app: event.app_name.clone(),
                    target_element,
                    is_critical,
                    is_variable: false,
                    variable_name: None,
                }
            })
            .collect()
    }
}

fn format_step_description(event: &CapturedEvent) -> String {
    let target_desc = event
        .target
        .as_ref()
        .and_then(|t| {
            t.title
                .as_ref()
                .or(t.label.as_ref())
                .or(t.role.as_ref())
                .cloned()
        })
        .unwrap_or_else(|| "element".to_string());

    match &event.event_type {
        crate::models::event::EventType::MouseClick => {
            format!("Click on \"{}\" in {}", target_desc, event.app_name)
        }
        crate::models::event::EventType::MouseDoubleClick => {
            format!("Double-click on \"{}\" in {}", target_desc, event.app_name)
        }
        crate::models::event::EventType::MouseRightClick => {
            format!("Right-click on \"{}\" in {}", target_desc, event.app_name)
        }
        crate::models::event::EventType::KeyPress | crate::models::event::EventType::TextInput => {
            format!("Type text in {}", event.app_name)
        }
        crate::models::event::EventType::KeyCombo => {
            format!("Press key combo in {}", event.app_name)
        }
        crate::models::event::EventType::WindowFocus => {
            format!("Switch to {}", event.window_title)
        }
        crate::models::event::EventType::Scroll => {
            format!("Scroll in {}", event.app_name)
        }
        _ => format!("Action in {}", event.app_name),
    }
}

fn is_critical_action(event: &CapturedEvent) -> bool {
    let critical_keywords = ["submit", "save", "send", "delete", "remove", "confirm", "approve"];

    if let Some(ref target) = event.target {
        let text = [
            target.title.as_deref().unwrap_or(""),
            target.label.as_deref().unwrap_or(""),
            target.role.as_deref().unwrap_or(""),
        ]
        .join(" ")
        .to_lowercase();

        return critical_keywords.iter().any(|k| text.contains(k));
    }

    false
}

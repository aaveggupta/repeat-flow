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

        let (suggested_steps, variable_indices) = if is_repetitive {
            let (steps, event_to_step) = self.generate_steps_with_mapping(&sequences[0]);
            let raw_indices = find_variable_positions(&normalized);
            // Remap from event-space to step-space, dropping indices
            // for events that were filtered out during step generation.
            let remapped: Vec<usize> = raw_indices
                .iter()
                .filter_map(|&event_idx| {
                    event_to_step.get(event_idx).copied().flatten()
                })
                .collect();
            (steps, remapped)
        } else {
            (Vec::new(), Vec::new())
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

    /// Returns (steps, event_to_step_map) where event_to_step_map[i] is
    /// Some(step_index) if event i produced a step, or None if filtered out.
    fn generate_steps_with_mapping(
        &self,
        events: &[&CapturedEvent],
    ) -> (Vec<WorkflowStep>, Vec<Option<usize>>) {
        let mut event_to_step: Vec<Option<usize>> = vec![None; events.len()];
        let mut step_index = 0usize;

        let steps = events
            .iter()
            .enumerate()
            .filter_map(|(event_idx, event)| {
                // Only generate steps for event types that the replay
                // executor can actually execute.  KeyCombo, Scroll,
                // FocusWindow, and other unimplemented types are
                // filtered out so automations contain only actionable
                // steps.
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
                    crate::models::event::EventType::KeyPress => {
                        // Value is either a direct character (from
                        // CGEventKeyboardGetUnicodeString) or legacy
                        // "keycode:N" format.
                        let text = event.value.as_deref()
                            .and_then(|v| {
                                if let Some(code) = parse_keycode(v) {
                                    // Legacy keycode — only produce a Type
                                    // step for printable characters.  Non-
                                    // printable keys (Return, arrows, etc.)
                                    // would be typed literally otherwise.
                                    keycode_to_char(code).map(|c| c.to_string())
                                } else {
                                    // Direct character from capture.
                                    Some(v.to_string())
                                }
                            });
                        // Skip non-printable keycodes entirely — they
                        // cannot be meaningfully replayed as Type steps.
                        text.map(|t| StepAction::Type { text: t })?
                    }
                    crate::models::event::EventType::TextInput => StepAction::Type {
                        text: event.value.clone().unwrap_or_default(),
                    },
                    // Skip event types that the replay executor cannot
                    // handle yet (KeyCombo, Scroll, FocusWindow, etc.).
                    _ => return None,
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

                let idx = step_index;
                step_index += 1;
                event_to_step[event_idx] = Some(idx);

                Some(WorkflowStep {
                    index: idx,
                    action,
                    description,
                    target_app: event.app_name.clone(),
                    target_element,
                    is_critical,
                    is_variable: false,
                    variable_name: None,
                })
            })
            .collect();

        (steps, event_to_step)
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

/// Convert a macOS virtual keycode to its character (US QWERTY layout).
fn keycode_to_char(keycode: i64) -> Option<char> {
    match keycode {
        0 => Some('a'),  1 => Some('s'),  2 => Some('d'),  3 => Some('f'),
        4 => Some('h'),  5 => Some('g'),  6 => Some('z'),  7 => Some('x'),
        8 => Some('c'),  9 => Some('v'), 11 => Some('b'), 12 => Some('q'),
       13 => Some('w'), 14 => Some('e'), 15 => Some('r'), 16 => Some('y'),
       17 => Some('t'), 18 => Some('1'), 19 => Some('2'), 20 => Some('3'),
       21 => Some('4'), 22 => Some('6'), 23 => Some('5'), 24 => Some('='),
       25 => Some('9'), 26 => Some('7'), 27 => Some('-'), 28 => Some('8'),
       29 => Some('0'), 30 => Some(']'), 31 => Some('o'), 32 => Some('u'),
       33 => Some('['), 34 => Some('i'), 35 => Some('p'), 37 => Some('l'),
       38 => Some('j'), 39 => Some('\''), 40 => Some('k'), 41 => Some(';'),
       42 => Some('\\'), 43 => Some(','), 44 => Some('/'), 45 => Some('n'),
       46 => Some('m'), 47 => Some('.'), 49 => Some(' '), 50 => Some('`'),
        _ => None,
    }
}

/// Parse a "keycode:N" string and return the keycode number.
fn parse_keycode(value: &str) -> Option<i64> {
    value.strip_prefix("keycode:")
        .and_then(|s| s.parse().ok())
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

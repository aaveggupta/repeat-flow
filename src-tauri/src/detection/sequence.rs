use crate::models::event::{CapturedEvent, EventType};

#[derive(Debug, Clone)]
pub struct NormalizedAction {
    pub event_type: EventType,
    pub app_name: String,
    pub target_role: Option<String>,
    pub target_title: Option<String>,
}

impl NormalizedAction {
    pub fn from_event(event: &CapturedEvent) -> Self {
        Self {
            event_type: event.event_type.clone(),
            app_name: event.app_name.clone(),
            target_role: event.target.as_ref().and_then(|t| t.role.clone()),
            target_title: event.target.as_ref().and_then(|t| t.title.clone()),
        }
    }

    pub fn structural_key(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            serde_json::to_string(&self.event_type).unwrap_or_default(),
            self.app_name,
            self.target_role.as_deref().unwrap_or("_"),
            self.target_title.as_deref().unwrap_or("_"),
        )
    }
}

pub fn compute_similarity(seq_a: &[NormalizedAction], seq_b: &[NormalizedAction]) -> f64 {
    if seq_a.is_empty() || seq_b.is_empty() {
        return 0.0;
    }

    let lcs_len = longest_common_subsequence(seq_a, seq_b);
    let max_len = seq_a.len().max(seq_b.len()) as f64;

    lcs_len as f64 / max_len
}

fn longest_common_subsequence(a: &[NormalizedAction], b: &[NormalizedAction]) -> usize {
    let m = a.len();
    let n = b.len();
    let mut dp = vec![vec![0usize; n + 1]; m + 1];

    for i in 1..=m {
        for j in 1..=n {
            if a[i - 1].structural_key() == b[j - 1].structural_key() {
                dp[i][j] = dp[i - 1][j - 1] + 1;
            } else {
                dp[i][j] = dp[i - 1][j].max(dp[i][j - 1]);
            }
        }
    }

    dp[m][n]
}

pub fn find_variable_positions(
    sequences: &[Vec<NormalizedAction>],
) -> Vec<usize> {
    if sequences.len() < 2 {
        return Vec::new();
    }

    let reference = &sequences[0];
    let mut variable_indices = Vec::new();

    for (i, action) in reference.iter().enumerate() {
        let is_variable = sequences[1..].iter().any(|seq| {
            if i >= seq.len() {
                return true;
            }
            // Same structural position but different value suggests a variable
            action.structural_key() != seq[i].structural_key()
        });

        if is_variable {
            variable_indices.push(i);
        }
    }

    variable_indices
}

use serde_json::Value;

/// A step that has completed successfully, along with the output its
/// forward action produced. The compensating action needs this output
/// (e.g. a reservation ID to release), so it must be retained until the
/// saga either finishes or needs to roll back.
#[derive(Debug, Clone)]
pub struct CompletedStep {
    pub step_index: usize,
    pub step_name: String,
    pub output: Value,
}

/// Tracks which steps in a saga have completed so far, in execution order.
/// When a later step fails, the executor pops from this stack (LIFO) to
/// compensate already-completed steps in reverse.
#[derive(Debug, Default, Clone)]
pub struct CompensationStack {
    completed: Vec<CompletedStep>,
}

impl CompensationStack {
    pub fn new() -> Self {
        Self {
            completed: Vec::new(),
        }
    }

    pub fn push(&mut self, step_index: usize, step_name: impl Into<String>, output: Value) {
        self.completed.push(CompletedStep {
            step_index,
            step_name: step_name.into(),
            output,
        });
    }

    /// Pop the most recently completed step, for LIFO compensation.
    pub fn pop(&mut self) -> Option<CompletedStep> {
        self.completed.pop()
    }

    pub fn is_empty(&self) -> bool {
        self.completed.is_empty()
    }

    pub fn len(&self) -> usize {
        self.completed.len()
    }

    pub fn completed_steps(&self) -> &[CompletedStep] {
        &self.completed
    }
}

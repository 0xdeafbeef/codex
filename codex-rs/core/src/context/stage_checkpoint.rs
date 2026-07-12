use super::ContextualUserFragment;

const STAGE_CHECKPOINT_OPEN_TAG: &str = "<stage_checkpoint>";
const STAGE_CHECKPOINT_CLOSE_TAG: &str = "</stage_checkpoint>";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StageCheckpoint {
    completed_stage: String,
    handoff: String,
    next_stage: String,
}

impl StageCheckpoint {
    pub(crate) fn new(completed_stage: String, handoff: String, next_stage: String) -> Self {
        Self {
            completed_stage,
            handoff,
            next_stage,
        }
    }
}

impl ContextualUserFragment for StageCheckpoint {
    fn role(&self) -> &'static str {
        "user"
    }

    fn markers(&self) -> (&'static str, &'static str) {
        Self::type_markers()
    }

    fn type_markers() -> (&'static str, &'static str) {
        (STAGE_CHECKPOINT_OPEN_TAG, STAGE_CHECKPOINT_CLOSE_TAG)
    }

    fn body(&self) -> String {
        format!(
            "\nCompleted stage:\n{}\n\nHandoff:\n{}\n\nNext stage:\n{}\n",
            self.completed_stage, self.handoff, self.next_stage
        )
    }
}

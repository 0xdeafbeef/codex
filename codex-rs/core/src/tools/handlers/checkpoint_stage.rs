use crate::context::ContextualUserFragment;
use crate::context::StageCheckpoint;
use crate::function_tool::FunctionCallError;
use crate::tools::context::FunctionToolOutput;
use crate::tools::context::ToolInvocation;
use crate::tools::context::ToolPayload;
use crate::tools::context::boxed_tool_output;
use crate::tools::handlers::checkpoint_stage_spec::CHECKPOINT_STAGE_TOOL_NAME;
use crate::tools::handlers::checkpoint_stage_spec::create_checkpoint_stage_tool;
use crate::tools::handlers::parse_arguments;
use crate::tools::registry::CoreToolRuntime;
use crate::tools::registry::ToolExecutor;
use codex_tools::ToolName;
use codex_tools::ToolSpec;
use serde::Deserialize;

const MIN_RECLAIMABLE_TOKENS: i64 = 64_000;
const MAX_CHECKPOINT_BYTES: usize = 8 * 1024;

pub struct CheckpointStageHandler;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckpointStageArgs {
    completed_stage: String,
    handoff: String,
    next_stage: String,
}

impl ToolExecutor<ToolInvocation> for CheckpointStageHandler {
    fn tool_name(&self) -> ToolName {
        ToolName::plain(CHECKPOINT_STAGE_TOOL_NAME)
    }

    fn spec(&self) -> ToolSpec {
        create_checkpoint_stage_tool()
    }

    fn handle(&self, invocation: ToolInvocation) -> codex_tools::ToolExecutorFuture<'_> {
        Box::pin(async move {
            let ToolPayload::Function { arguments } = invocation.payload else {
                return Err(FunctionCallError::RespondToModel(
                    "checkpoint_stage received unsupported payload".to_string(),
                ));
            };
            let args: CheckpointStageArgs = parse_arguments(&arguments)?;
            let completed_stage = args.completed_stage.trim();
            let handoff = args.handoff.trim();
            let next_stage = args.next_stage.trim();
            if completed_stage.is_empty() || handoff.is_empty() || next_stage.is_empty() {
                return Err(FunctionCallError::RespondToModel(
                    "completed_stage, handoff, and next_stage must all be non-empty".to_string(),
                ));
            }
            if completed_stage == next_stage {
                return Err(FunctionCallError::RespondToModel(
                    "next_stage must describe work remaining after completed_stage".to_string(),
                ));
            }

            let active_context_tokens = invocation.session.get_total_token_usage().await;
            let window = invocation.session.auto_compact_window_snapshot().await;
            let reclaimable_tokens = window
                .prefill_input_tokens
                .map(|prefill| active_context_tokens.saturating_sub(prefill));
            if reclaimable_tokens.is_none_or(|tokens| tokens < MIN_RECLAIMABLE_TOKENS) {
                return Err(FunctionCallError::RespondToModel(format!(
                    "checkpoint_stage requires at least {MIN_RECLAIMABLE_TOKENS} reclaimable context tokens"
                )));
            }
            if window.stage_checkpoint_claimed {
                return Err(FunctionCallError::RespondToModel(
                    "checkpoint_stage may be called only once per context window".to_string(),
                ));
            }
            if invocation
                .session
                .services
                .agent_control
                .has_active_thread_spawn_descendants(invocation.session.thread_id)
                .await
                .unwrap_or(true)
            {
                return Err(FunctionCallError::RespondToModel(
                    "checkpoint_stage requires all subagents to finish first".to_string(),
                ));
            }

            let checkpoint = StageCheckpoint::new(
                completed_stage.to_string(),
                handoff.to_string(),
                next_stage.to_string(),
            );
            let rendered = checkpoint.render();
            if rendered.len() > MAX_CHECKPOINT_BYTES {
                return Err(FunctionCallError::RespondToModel(format!(
                    "checkpoint_stage handoff must not exceed {MAX_CHECKPOINT_BYTES} bytes"
                )));
            }
            if !invocation
                .session
                .queue_stage_checkpoint(
                    invocation.turn.sub_id.clone(),
                    ContextualUserFragment::into(checkpoint),
                )
                .await
            {
                return Err(FunctionCallError::RespondToModel(
                    "checkpoint_stage may be called only once per context window".to_string(),
                ));
            }

            Ok(boxed_tool_output(FunctionToolOutput::from_text(
                "Stage checkpoint accepted; the next model request will start in a new context window."
                    .to_string(),
                Some(true),
            )))
        })
    }
}

impl CoreToolRuntime for CheckpointStageHandler {}

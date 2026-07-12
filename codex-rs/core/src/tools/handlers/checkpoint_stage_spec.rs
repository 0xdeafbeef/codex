use codex_tools::JsonSchema;
use codex_tools::ResponsesApiTool;
use codex_tools::ToolSpec;
use std::collections::BTreeMap;

pub(crate) const CHECKPOINT_STAGE_TOOL_NAME: &str = "checkpoint_stage";

pub fn create_checkpoint_stage_tool() -> ToolSpec {
    let properties = BTreeMap::from([
        (
            "completed_stage".to_string(),
            JsonSchema::string(Some("The verified stage that just completed.".to_string())),
        ),
        (
            "handoff".to_string(),
            JsonSchema::string(Some(
                "Durable state needed to continue without the discarded history, including objective, decisions, changed state, verification, and open risks."
                    .to_string(),
            )),
        ),
        (
            "next_stage".to_string(),
            JsonSchema::string(Some(
                "The concrete remaining stage and its completion criterion.".to_string(),
            )),
        ),
    ]);

    ToolSpec::Function(ResponsesApiTool {
        name: CHECKPOINT_STAGE_TOOL_NAME.to_string(),
        description: r#"Commit a verified stage boundary and start a smaller context window.

Use this only when substantial work remains after a completed stage. Before calling it, finish relevant verification and wait for all subagents. The handoff must preserve the active objective, decisions and invariants, changed state, verification, open risks, active skills, and the exact next stage. Do not use it merely because a small subtask finished or when the overall user task is complete."#
            .to_string(),
        strict: false,
        defer_loading: None,
        parameters: JsonSchema::object(
            properties,
            Some(vec![
                "completed_stage".to_string(),
                "handoff".to_string(),
                "next_stage".to_string(),
            ]),
            Some(false.into()),
        ),
        output_schema: None,
    })
}

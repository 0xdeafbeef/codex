# Downstream Codex fork

This checkout carries a small downstream patch stack for long-running, multi-agent work. The
changes are intentionally split into two commits so each behavior can be reviewed or rebased
independently.

## 1. Preserve prompt cache lineage across forked agents

Full-history and bounded-history subagents inherit the effective prompt-cache key of their live
parent. Fresh agents keep their own key. This lets sibling forks reuse the cached parent prefix.

The same commit permits full-history children to override the model or reasoning effort while
continuing to inherit the parent agent type. Backend caches remain partitioned by model and
reasoning effort: the first child in a new partition is cold, while later siblings with the same
parent snapshot, model, effort, and cache lineage can reuse that prefix.

## 2. Add guarded stage checkpoints

When the `token_budget` feature is enabled, `checkpoint_stage` replaces the unstructured
`new_context_window` tool. It accepts a completed-stage description, a durable handoff, and the
next stage, then starts a new context window after the current tool call finishes.

The host reinjects its existing world state and the model-authored handoff as user-role context.
The tool is available only when at least 64,000 tokens accumulated after the current window's
prefill, no descendant agent is active, and the current window has not already used a checkpoint.
The handoff is capped at 8 KiB. The next stage must be non-empty and distinct from the completed
stage.

The checkpoint should explicitly preserve the active objective, decisions and invariants, changed
state, verification, open risks, active skills, and the next completion criterion. Not all of that
state is independently durable in the host yet, so it must not be omitted from the handoff.

Manual `/compact` retains the normal upstream remote/local summarization behavior. Token-budget
automatic resets still use the existing fast window-reset path.

## Validation

From `codex-rs/`:

```text
just test -p codex-core
just fix -p codex-core
just fmt
```

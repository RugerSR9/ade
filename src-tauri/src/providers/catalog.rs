//! Static model catalog. Costs are USD per million tokens (approximate, 2026).

use crate::model::ModelInfo;

fn m(
    id: &str,
    label: &str,
    ctx: u32,
    cin: f64,
    cout: f64,
    tools: bool,
) -> ModelInfo {
    ModelInfo {
        id: id.into(),
        label: label.into(),
        context_window: ctx,
        input_cost_per_mtok: cin,
        output_cost_per_mtok: cout,
        supports_tools: tools,
    }
}

pub fn anthropic_models() -> Vec<ModelInfo> {
    vec![
        m("claude-opus-4-5", "Claude Opus 4.5", 200_000, 5.0, 25.0, true),
        m("claude-sonnet-4-5", "Claude Sonnet 4.5", 200_000, 3.0, 15.0, true),
        m("claude-haiku-4-5", "Claude Haiku 4.5", 200_000, 1.0, 5.0, true),
    ]
}

pub fn openai_models() -> Vec<ModelInfo> {
    vec![
        m("gpt-5.1", "GPT-5.1", 256_000, 5.0, 20.0, true),
        m("gpt-5.1-mini", "GPT-5.1 mini", 256_000, 0.5, 2.0, true),
        m("o4", "o4 (reasoning)", 256_000, 8.0, 32.0, true),
    ]
}

pub fn xai_models() -> Vec<ModelInfo> {
    vec![
        m("grok-4", "Grok 4", 256_000, 3.0, 15.0, true),
        m("grok-4-fast", "Grok 4 Fast", 256_000, 0.5, 2.5, true),
    ]
}

use crate::models::action_plan::ActionPlan;
use anyhow::{Context, Ok};
use async_openai::types::chat::{
    ChatCompletionRequestSystemMessageArgs, ChatCompletionRequestUserMessageArgs,
    CreateChatCompletionRequestArgs, ResponseFormat,
};

pub async fn chat_complete_structured(
    model: &str,
    system: Option<&str>,
    prompt: &str,
) -> anyhow::Result<ActionPlan> {
    let client = async_openai::Client::new();
    let mut messages = vec![];
    let schema = schemars::schema_for!(ActionPlan);
    let schema_json = serde_json::to_string_pretty(schema.as_value())?;
    let system_prompt = format!(
        "{}\n\nReturn only one valid JSON object matching this JSON schema. Do not include Markdown, comments, or extra text.\n\n{}",
        system.unwrap_or("You are a helpful assistant."),
        schema_json
    );

    messages.push(
        ChatCompletionRequestSystemMessageArgs::default()
            .content(system_prompt)
            .build()?
            .into(),
    );

    messages.push(
        ChatCompletionRequestUserMessageArgs::default()
            .content(prompt)
            .build()?
            .into(),
    );

    let request = CreateChatCompletionRequestArgs::default()
        .model(model)
        .messages(messages)
        .response_format(ResponseFormat::JsonObject)
        .max_tokens(2048_u32)
        .build()?;

    let response = client.chat().create(request).await?;

    tracing::info!("response: {:#?}", response);
    let plan: ActionPlan = response
        .choices
        .into_iter()
        .next()
        .and_then(|c| c.message.content)
        .ok_or_else(|| anyhow::anyhow!("No content in response"))
        .and_then(|s| {
            serde_json::from_str(&s)
                .with_context(|| format!("Failed to parse structured response as ActionPlan: {s}"))
        })?;

    Ok(plan)
}

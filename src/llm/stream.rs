use async_openai::types::chat::{
    ChatCompletionRequestSystemMessageArgs, ChatCompletionRequestUserMessageArgs,
    CreateChatCompletionRequestArgs,
};
use async_stream::stream;
use backon::{ExponentialBuilder, Retryable};
use futures::{Stream, StreamExt};

fn chat_stream(
    model: &str,
    system: Option<&str>,
    prompt: &str,
) -> impl Stream<Item = anyhow::Result<String>> {
    let model = model.to_owned();
    let system = system.map(str::to_owned);
    let prompt = prompt.to_owned();

    stream! {
        let client = async_openai::Client::new();
        let mut messages = vec![];

        if let Some(system) = system.as_deref() {
            messages.push(
                ChatCompletionRequestSystemMessageArgs::default()
                    .content(system)
                    .build()?
                    .into(),
            );
        }

        messages.push(
            ChatCompletionRequestUserMessageArgs::default()
                .content(prompt.as_str())
                .build()?
                .into(),
        );

        let request = CreateChatCompletionRequestArgs::default()
            .model(model)
            .messages(messages)
            .max_tokens(2048_u32)
            .build()?;

        let mut stream = client.chat().create_stream(request).await?;
        while let Some(response_result) = stream.next().await {
            match response_result {
                Ok(chunk) => {
                    if let Some(choice) = chunk.choices.first()
                        && let Some(new_text) = &choice.delta.content {
                        yield Ok(new_text.clone());
                    }
                }
                Err(err) => {
                    yield Err(err.into());
                }
            }
        }
    }
}

pub async fn chat_stream_with_retry(
    model: &str,
    system: Option<&str>,
    prompt: &str,
) -> anyhow::Result<String> {
    let op = || async {
        let s = chat_stream(model, system, prompt);
        futures::pin_mut!(s);
        let mut output = String::new();
        while let Some(result) = s.next().await {
            match result {
                Ok(txt) => {
                    output.push_str(&txt);
                }
                Err(err) => {
                    tracing::error!("\nError while streaming: {}", err);
                    return Err(err);
                }
            }
        }
        Ok(output)
    };
    op.retry(ExponentialBuilder::default().with_max_times(3))
        .await
}

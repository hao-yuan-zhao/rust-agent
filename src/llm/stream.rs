use std::{alloc::System, sync::Arc};

use async_openai::types::chat::{
    ChatCompletionRequestSystemMessageArgs, ChatCompletionRequestUserMessageArgs,
    CreateChatCompletionRequestArgs, PredictionContent::Content,
};
use futures::{Stream, StreamExt};
use async_stream::stream;

pub  fn chat_stream(
    model: &str,
    system: Option<&str>,
    prompt: &str,
) -> impl Stream<Item = anyhow::Result<String>> {
    stream!{
    let client = async_openai::Client::new();
    let mut messages = vec![];
    if let Some(system) = system {
        messages.push(
            ChatCompletionRequestSystemMessageArgs::default()
                .content(system)
                .build()?
                .into(),
        );
    }
    messages.push(
        ChatCompletionRequestUserMessageArgs::default()
            .content(prompt)
            .build()?
            .into(),
    );

    let request = CreateChatCompletionRequestArgs::default()
        .model(model)
        .messages(messages)
        .max_tokens(2048u32)
        .build()?;

    let mut stream = client.chat().create_stream(request).await?;

    while let Some(response_result) = stream.next().await {
        match response_result {
            Ok(response) => {
                if let Some(choice) =  response.choices.first()
                    && let Some(new_txt) = &choice.delta.content {
                        yield Ok(new_txt.clone());
                    }
            }
            Err(e) => {
                yield Err(e.into());
            }
        }
    }
    }
}

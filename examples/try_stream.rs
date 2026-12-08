use anyhow::Result;

use rust_agent::llm::{stream::chat_stream};
use futures::StreamExt;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv()?;

    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let chat_response = chat_stream(
        "deepseek-flash",
        Some("你是一个全能助手"),
        "如何学好英语？",
    );

    futures::pin_mut!(chat_response);
    let mut output= String::new();
    while let Some(result) = chat_response.next().await {
        match result {
            Ok(text) => {
                output.push_str(&text);
                print!("{}", text);
            }
            Err(e) => {
                tracing::error!("Error while streaming: {}", e);
                return Err(e);
            }
        }
    }
    print!("\n-----------------------------------");

    Ok(())
}

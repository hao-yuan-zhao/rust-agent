use anyhow::Result;

use rust_agent::llm::structured::chat_complete_structured;


#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv()?;

    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let chat_response = chat_complete_structured(
        "deepseek-flash",
        Some("你是一个通用人工智能助手"),
        "如何看待youtube？",
    )
    .await?;

    println!("Response: {chat_response:#?}" );

    Ok(())
}

mod constant;
mod llm;

use anyhow::Ok;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

use crate::{constant::DEEPSEEK_V4, llm::complete::chat_complete};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv()?;

    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let content = chat_complete(
        DEEPSEEK_V4,
        Some("你是一个乐于助人的助手"),
        "爱尔兰的首都是哪里？",
    )
    .await?;

    println!("Response: {}", content);
    Ok({})
}

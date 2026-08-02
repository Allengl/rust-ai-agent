mod agent;
mod constant;
mod gaia;
mod llm;
mod models;
mod tools;

use tracing::Level;
use tracing_subscriber::FmtSubscriber;

use crate::{constant::DEEPSEEK_V4, llm::structured::chat_complete_structured};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv()?;

    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let plan = chat_complete_structured(
        DEEPSEEK_V4,
        Some("你是一个全能的助手"),
        "我要去美加墨世界杯，如何安排？",
    )
    .await?;

    println!("Response: {plan:#?}");
    Ok(())
}

use ai_agent::{constant::DEEPSEEK_V4, llm::stream::chat_stream};
use futures::StreamExt;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv()?;

    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let s = chat_stream(
        DEEPSEEK_V4,
        Some("你是一个全能的助手"),
        "论语最经典的文章是哪篇？",
    );
    futures::pin_mut!(s);
    let mut output = String::new();
    while let Some(result) = s.next().await {
        match result {
            Ok(txt) => {
                output.push_str(&txt);
                print!("{txt}");
            }
            Err(err) => {
                tracing::error!("\nError while streaming: {err:?}");
                return Err(err);
            }
        }
    }

    println!("Response: {output}");
    println!("-------------------");
    Ok(())
}

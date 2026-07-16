use std::collections::HashMap;

use ai_agent::{
    gaia::{dataset::load_gaia_level1, evaluator::evaluate_gaia_single, models::GaiaEvalResult},
    llm::semaphore::get_semaphore,
};
use tokio::task::JoinSet;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    gaia_level1_experiment().await
}

const MODELS: &[&str] = &["deepseek-v4-pro"];

pub async fn gaia_level1_experiment() -> anyhow::Result<()> {
    let problems = load_gaia_level1().await?;
    let mut set = JoinSet::new();
    for model in MODELS.iter() {
        for problem in problems.iter() {
            let problem = problem.clone();
            set.spawn(async move {
                let _permit = get_semaphore().acquire().await?;
                let eval = evaluate_gaia_single(problem, model).await;
                Ok::<_, anyhow::Error>(eval)
            });
        }
    }
    let mut results: HashMap<String, Vec<GaiaEvalResult>> = HashMap::new();
    while let Some(res) = set.join_next().await {
        match res {
            Ok(Ok(eval)) => {
                tracing::info!("{eval:#?}");
                results.entry(eval.model.clone()).or_default().push(eval);
            }
            Ok(Err(e)) => tracing::error!("eval failed: {e}"),
            Err(e) => tracing::error!("task panicked: {e}"),
        }
    }

    for (model, evals) in &results {
        let correct = evals.iter().filter(|e| e.correct).count();
        let total = evals.len();
        let pct = correct as f64 / total as f64 * 100.0;
        tracing::info!("{model}: {correct}/{total} {pct:.1}%");
    }

    Ok(())
}

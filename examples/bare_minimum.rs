use agent_framework::AiAgent;
use dotenvy::dotenv;
use eyre::Result;
use std::env;

/// This example is all about the bare minimal use of the ai agent, creating loop where the user can send
/// messages back and forth between an llm *without* history or tools. Basically just a loop and chat.
#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenv().ok();

    let api_base_url = env::var("OPEN_AI_API_BASE_URL")?;
    let api_key = env::var("OPEN_AI_API_KEY")?;
    let ai_model = env::var("AI_MODEL")?;
    let system_prompt = "You're an informational AI agent. Answer questions cheerfully while using the least amount of tokens possible.".to_owned();
    let mut ai_agent = AiAgent::new(api_base_url, api_key, system_prompt, ai_model);

    ai_agent.run().await;

    Ok(())
}

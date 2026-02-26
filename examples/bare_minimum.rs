use agent_framework::{AiAgent, message::Message};
use clap::Parser;
use dotenvy::dotenv;
use eyre::Result;
use tokio::sync::mpsc::{channel, unbounded_channel};
use std::env;

/// This example is all about the bare minimal use of the ai agent, creating loop where the user can send
/// messages back and forth between an llm *without* history or tools. Basically just a loop and chat.
#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenv().ok();

    let args = Args::parse();
    let api_base_url = env::var("OPEN_AI_API_BASE_URL")?;
    let api_key = env::var("OPEN_AI_API_KEY")?;
    let ai_model = env::var("AI_MODEL")?;
    let system_prompt = "You're an informational AI agent. Answer questions cheerfully while using the least amount of tokens possible.".to_owned();

    if args.dev_cli {
        let (user_input_sender, user_input_receiver) = unbounded_channel::<String>();
        let (agent_input_sender, agent_input_receiver) = unbounded_channel::<Message>();

        let agent = tokio::spawn(async move {
            let mut ai_agent = AiAgent::new(api_base_url, api_key, system_prompt, ai_model);

            ai_agent.run(Some(user_input_receiver), Some(agent_input_sender)).await;
            
        });

        cli::run(user_input_sender, agent_input_receiver)?;
    } else {
        let mut ai_agent = AiAgent::new(api_base_url, api_key, system_prompt, ai_model);

        ai_agent.run(None, None).await;
    }

    Ok(())
}

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    pub dev_cli: bool,
}

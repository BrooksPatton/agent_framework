use agent_framework::{AiAgent, config::AgentConfig, message::Message};
use clap::Parser;
use dotenvy::dotenv;
use eyre::Result;
use std::env;
use tokio::sync::mpsc::unbounded_channel;

/// This example is all about the bare minimal use of the ai agent, creating loop where the user can send
/// messages back and forth between an llm *without* history or tools. Basically just a loop and chat.
#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenv().ok();

    let args = Args::parse();
    let mut config = AgentConfig::builder()
        .set_ai_base_url(env::var("OPEN_AI_API_BASE_URL")?)
        .set_ai_key(env::var("OPEN_AI_API_KEY")?)
        .set_ai_model(env::var("AI_MODEL")?)
        .set_system_prompt("You're an informational AI agent. Answer questions cheerfully while using the least amount of tokens possible.");

    if args.dev_cli {
        let (user_input_sender, user_input_receiver) = unbounded_channel::<String>();
        let (agent_output_sender, agent_input_receiver) = unbounded_channel::<Message>();

        config = config
            .set_user_input_receiver(user_input_receiver)
            .set_agent_output_sender(agent_output_sender);

        tokio::spawn(async move {
            let mut ai_agent = AiAgent::new(config.build().unwrap());

            ai_agent.run().await;
        });

        cli::run(user_input_sender, agent_input_receiver)?;
    } else {
        let mut ai_agent = AiAgent::new(config.build()?);

        ai_agent.run().await;
    }

    Ok(())
}

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    pub dev_cli: bool,
}

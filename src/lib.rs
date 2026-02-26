mod session;
mod message;

use std::io::{Write, stdin, stdout};

use async_openai::{Client, config::OpenAIConfig};
use eyre::{Context, Result};

use crate::session::Session;

pub struct AiAgent {
    client: Client<OpenAIConfig>,
    session: Session,
}

impl AiAgent {
    pub fn new(ai_base_url: String, api_key: String, system_prompt: String, model: String) -> Self {
        let config = OpenAIConfig::new()
            .with_api_base(ai_base_url)
            .with_api_key(api_key);
        let client = Client::with_config(config);
        let mut session = Session::default();

        session.set_system_prompt(system_prompt);
        session.set_model(model);
        
        Self {
            client,
            session,
        }
    }

    pub async fn run(&mut self) {
        loop {
            let prompt = match get_user_prompt() {
                Ok(content) => content,
                Err(error) => {
                    eprintln!("Error getting user prompt: {error}");
                    continue;
                }
            };

            self.session.add_user_prompt(prompt);
            if let Err(error) = self.session.send(&self.client).await {
                eprintln!("Error sending message to llm: {error:?}");

                continue;
            }
        }
    }
}

fn get_user_prompt() -> Result<String> {
    let mut prompt = String::new();
    
    print!("> ");
    stdout().flush().context("Flushing standard out to print prompt")?;
    stdin().read_line(&mut prompt).context("getting user prompt")?;

    Ok(prompt)
}

mod session;
pub mod message;

use std::{env, fmt::Display, io::{Write, stdin, stdout}};
use async_openai::{Client, config::OpenAIConfig};
use eyre::{Context, Result};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use crate::{message::Message, session::Session};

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

    pub async fn run(&mut self, mut user_input_receiver: Option<UnboundedReceiver<String>>, mut agent_sender: Option<UnboundedSender<Message>>) {
        loop {
            let prompt = match get_user_prompt(user_input_receiver.as_mut()) {
                Ok(content) => content,
                Err(error) => {
                    logger(format!("Error getting user prompt: {error}"), LogLevel::Error);

                    continue;
                }
            };

            self.session.add_user_prompt(prompt);
            if let Err(error) = self.session.send(&self.client, agent_sender.as_mut()).await {
                logger(format!("Error sending message to llm: {error:?}"), LogLevel::Error);

                continue;
            }
        }
    }
}

fn get_user_prompt(user_input_receiver: Option<&mut UnboundedReceiver<String>>) -> Result<String> {
    if let Some(mut user_input) = user_input_receiver {
        let input = user_input.try_recv().context("Reading from the user input channel")?;
        logger(&input, LogLevel::Info);

        return Ok(input);
    }

    let mut prompt = String::new();
    
    print!("> ");
    stdout().flush().context("Flushing standard out to print prompt")?;
    stdin().read_line(&mut prompt).context("getting user prompt")?;

    Ok(prompt)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum LogLevel {
    None,
    Info,
    Error,
}

impl From<String> for LogLevel {
    fn from(value: String) -> Self {
        match value.to_lowercase().as_str() {
            "info" => Self::Info,
            "error" => Self::Error,
            _ => Self::None
        }
    }
}

impl Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let level = match self {
            Self::Info => "INFO",
            Self::Error => "ERROR",
            Self::None => "",
        };

        write!(f, "{level}")
    }
}

fn logger(message: impl Display, log_level: LogLevel) {
    let environment_log_level: LogLevel = env::var("LOG_LEVEL").unwrap_or_default().into();

    if matches!(environment_log_level, LogLevel::Error) || environment_log_level == log_level {
        println!("{log_level}::{message}");
    } 
}

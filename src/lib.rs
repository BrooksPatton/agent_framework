pub mod config;
pub mod message;
mod session;
pub mod tools;

use crate::{config::AgentConfig, session::Session};
use async_openai::{Client, config::OpenAIConfig};
use eyre::{Context, Result};
use std::{
    env,
    fmt::Display,
    io::{Write, stdin, stdout},
};

pub struct AiAgent {
    client: Client<OpenAIConfig>,
    session: Session,
    config: AgentConfig,
}

impl AiAgent {
    pub fn new(agent_config: AgentConfig) -> Self {
        let openai_config = OpenAIConfig::new()
            .with_api_base(&agent_config.ai_base_url)
            .with_api_key(&agent_config.ai_api_key);
        let client = Client::with_config(openai_config);
        let session = Session::new(&agent_config);

        Self {
            client,
            session,
            config: agent_config,
        }
    }

    pub async fn run(&mut self) {
        loop {
            let prompt = match get_user_prompt(&mut self.config) {
                Ok(content) => content,
                Err(error) => {
                    logger(
                        format!("Error getting user prompt: {error}"),
                        LogLevel::Error,
                    );

                    continue;
                }
            };

            self.session.add_user_prompt(prompt);
            if let Err(error) = self.session.send(&self.client, &mut self.config).await {
                logger(
                    format!("Error sending message to llm: {error:?}"),
                    LogLevel::Error,
                );

                continue;
            }
        }
    }
}

fn get_user_prompt(config: &mut AgentConfig) -> Result<String> {
    if let Some(user_input) = &mut config.user_input_receiver {
        let input = user_input
            .try_recv()
            .context("Reading from the user input channel")?;
        logger(&input, LogLevel::Info);

        return Ok(input);
    }

    let mut prompt = String::new();

    print!("> ");
    stdout()
        .flush()
        .context("Flushing standard out to print prompt")?;
    stdin()
        .read_line(&mut prompt)
        .context("getting user prompt")?;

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
            _ => Self::None,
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

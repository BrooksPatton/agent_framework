use crate::{LogLevel, config::AgentConfig, logger, message::Message, tools::AgentTool};
use async_openai::{Client, config::OpenAIConfig};
use eyre::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Default, Serialize)]
pub struct Session {
    model: String,
    messages: Vec<Message>,
    tools: Vec<AgentTool>,
}

impl Session {
    pub fn new(config: &AgentConfig) -> Self {
        let model = config.model.clone();
        let messages = vec![Message::new_system(config.system_prompt.clone())];
        let tools = config.tools.clone();

        Self {
            model,
            messages,
            tools,
        }
    }

    pub fn add_user_prompt(&mut self, content: String) {
        let message = Message::new_user(content);

        self.messages.push(message.clone());

        logger(format!("{message}"), LogLevel::Info);
    }

    pub async fn send(
        &mut self,
        client: &Client<OpenAIConfig>,
        config: &mut AgentConfig,
    ) -> Result<()> {
        let response: Value = client
            .chat()
            .create_byot(&self)
            .await
            .context("Sending request to llm")?;

        logger(format!("{response:#?}"), LogLevel::Info);

        let response: Response = serde_json::from_value(response)
            .context("Converting open ai api response to response object")?;
        let Some(ResponseChoice { message }) = response.choices.first() else {
            bail!("Error, missing response from LLMs");
        };

        self.messages.push(message.clone());
        if let Some(sender) = &mut config.agent_output_sender {
            sender
                .send(message.clone())
                .context("Sending message out of system")?;
        } else {
            println!("{message}");
        }

        Ok(())
    }
}

#[derive(Debug, Deserialize)]
struct Response {
    pub choices: Vec<ResponseChoice>,
}

#[derive(Debug, Deserialize)]
struct ResponseChoice {
    pub message: Message,
}

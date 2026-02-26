use async_openai::{Client, config::OpenAIConfig};
use eyre::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::mpsc::UnboundedSender;
use crate::{LogLevel, logger, message::Message};

#[derive(Debug, Default, Serialize)]
pub struct Session {
    model: String,
    messages: Vec<Message>,
}

impl Session {
    pub fn set_system_prompt(&mut self, prompt: String) {
        let message = Message::new_system(prompt.clone());

        self.messages.push(message);
        logger(format!("System prompt set to: {prompt}"), LogLevel::Info);
    }

    pub fn set_model(&mut self, model: String) {
        self.model = model.clone();

        logger(format!("Model set to {model}"), LogLevel::Info);
    }

    pub fn add_user_prompt(&mut self, content: String) {
        let message = Message::new_user(content);

        self.messages.push(message.clone());

        logger(format!("{message}"), LogLevel::Info);
    }

    pub async fn send(&mut self, client: &Client<OpenAIConfig>, agent_sender: Option<&mut UnboundedSender<Message>>) -> Result<()> {
        let response: Value = client
            .chat()
            .create_byot(&self)
            .await
            .context("Sending request to llm")?;

        logger(format!("{response:#?}"), LogLevel::Info);

        let response: Response = serde_json::from_value(response).context("Converting open ai api response to response object")?;
        let Some(ResponseChoice { message }) = response.choices.first() else {
            bail!("Error, missing response from LLMs");
        };

        self.messages.push(message.clone());
        if let Some(sender) = agent_sender {
            sender.send(message.clone()).context("Sending message out of system")?;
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


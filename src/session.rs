use async_openai::{Client, config::OpenAIConfig};
use eyre::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use crate::message::Message;

#[derive(Debug, Default, Serialize)]
pub struct Session {
    model: String,
    messages: Vec<Message>,
}

impl Session {
    pub fn set_system_prompt(&mut self, prompt: String) {
        let message = Message::new_system(prompt);

        self.messages.push(message);
    }

    pub fn set_model(&mut self, model: String) {
        self.model = model;
    }

    pub fn add_user_prompt(&mut self, content: String) {
        let message = Message::new_user(content);

        self.messages.push(message);
    }

    pub async fn send(&mut self, client: &Client<OpenAIConfig>) -> Result<()> {
        let response: Response = client
            .chat()
            .create_byot(&self)
            .await
            .context("Sending request to llm")?;
        let Some(ResponseChoice { message }) = response.choices.first() else {
            bail!("Error, missing response from LLMs");
        };

        self.messages.push(message.clone());
        println!("{message}");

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

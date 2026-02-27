use eyre::{Result, bail};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::{message::Message, tools::AgentTool};

pub struct AgentConfig {
    pub ai_base_url: String,
    pub ai_api_key: String,
    pub system_prompt: String,
    pub model: String,
    pub user_input_receiver: Option<UnboundedReceiver<String>>,
    pub agent_output_sender: Option<UnboundedSender<Message>>,
    pub tools: Vec<AgentTool>,
}

impl AgentConfig {
    pub fn builder() -> AgentConfigBuilder {
        AgentConfigBuilder::new()
    }
}

#[derive(Debug, Default)]
pub struct AgentConfigBuilder {
    pub ai_base_url: Option<String>,
    pub ai_api_key: Option<String>,
    pub system_prompt: String,
    pub model: Option<String>,
    pub user_input_receiver: Option<UnboundedReceiver<String>>,
    pub agent_output_sender: Option<UnboundedSender<Message>>,
    pub tools: Vec<AgentTool>,
}

impl AgentConfigBuilder {
    pub fn new() -> Self {
        let system_prompt = "You are a friendly, helpful AI agent.";

        Self {
            ai_base_url: None,
            ai_api_key: None,
            system_prompt: system_prompt.to_owned(),
            model: None,
            user_input_receiver: None,
            agent_output_sender: None,
            tools: vec![],
        }
    }

    pub fn set_ai_base_url(mut self, url: String) -> Self {
        self.ai_base_url = Some(url);

        self
    }

    pub fn set_ai_key(mut self, key: String) -> Self {
        self.ai_api_key = Some(key);

        self
    }

    pub fn set_ai_model(mut self, model: String) -> Self {
        self.model = Some(model);

        self
    }

    pub fn set_system_prompt(mut self, prompt: impl Into<String>) -> Self {
        self.system_prompt = prompt.into();

        self
    }

    pub fn set_user_input_receiver(mut self, receiver: UnboundedReceiver<String>) -> Self {
        self.user_input_receiver = Some(receiver);

        self
    }

    pub fn set_agent_output_sender(mut self, sender: UnboundedSender<Message>) -> Self {
        self.agent_output_sender = Some(sender);

        self
    }

    pub fn add_tool(mut self, tool: AgentTool) -> Self {
        self.tools.push(tool);

        self
    }

    pub fn build(self) -> Result<AgentConfig> {
        let Some(ai_base_url) = self.ai_base_url else {
            bail!("Missing ai base url");
        };
        let Some(ai_api_key) = self.ai_api_key else {
            bail!("Missing ai api key");
        };
        let Some(model) = self.model else {
            bail!("Missing model");
        };

        Ok(AgentConfig { ai_base_url, ai_api_key, system_prompt: self.system_prompt, model, user_input_receiver: self.user_input_receiver, agent_output_sender: self.agent_output_sender, tools: self.tools })
    }
}

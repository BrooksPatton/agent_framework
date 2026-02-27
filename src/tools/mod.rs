pub mod random_number;

use std::fmt::Debug;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Serialize, Clone, Default)]
pub struct AgentTool {
    #[serde(rename = "type")]
    tool_type: String,
    function: ToolFunction,
}

impl AgentTool {
    pub fn new() -> Self {
        let tool_type = "function";
        
        Self {
            tool_type: tool_type.to_owned(),
            function: ToolFunction::default(),
        }
    }

    pub fn function_name(mut self, name: &str) -> Self {
        self.function.name = name.to_owned();

        self
    }

    pub fn function_description(mut self, description: &str) -> Self {
        self.function.description = description.to_owned();

        self
    }
}

#[derive(Debug, Serialize, Clone, Default)]
pub struct ToolFunction {
    pub name: String,
    pub description: String,
    pub parameters: ToolFunctionParameters
}

#[derive(Debug, Serialize, Clone, Default)]
pub struct ToolFunctionParameters {
    #[serde(rename = "type")]
    pub parameter_type: String,
    pub properties: Value,
    pub required: Vec<String>,
}


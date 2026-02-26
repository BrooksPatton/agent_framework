use std::fmt::Display;

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct Message {
    role: Role,
    pub content: String,
}

impl Message {
    pub fn new_system(content: String) -> Self {
        let role = Role::System;

        Self {
            role,
            content,
        }
    }

    pub fn new_user(content: String) -> Self {
        let role = Role::User;

        Self {
            role,
            content,
        }    
    }
}

impl Display for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let role = self.role;
        let content = &self.content;

        write!(f, "{role}: {content}")
    }
}

#[derive(Debug, Default, Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    #[default]
    System,
    User,
    Assistant,
}

impl Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let role = match self {
            Role::System => "System",
            Role::User => "User",
            Role::Assistant => "Assistant",
        };

        write!(f, "{role}")
    }
}

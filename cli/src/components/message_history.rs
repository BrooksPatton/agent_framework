use anathema::{component::Component, state::{List, State, Value}};
use crate::AppMessage;

#[derive(Debug, Default, State)]
pub struct MessageHistoryState {
    messages: Value<List<String>>,
}

pub struct MessageHistory;

impl Component for MessageHistory {
    type State = MessageHistoryState;

    type Message = AppMessage;

    fn on_message(
            &mut self,
            message: Self::Message,
            state: &mut Self::State,
            mut _children: anathema::component::Children<'_, '_>,
            mut _context: anathema::component::Context<'_, '_, Self::State>,
        ) {
        match message {
            AppMessage::MessageFromAgent(agent_message) => {
                let ai_response = format!("{agent_message}");

                state.messages.push(ai_response);
            }
            AppMessage::MessageSendToAgent(prompt) => {
                state.messages.push(format!("User: {prompt}"));
            }
        }
    }
}


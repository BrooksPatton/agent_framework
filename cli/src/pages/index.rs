use agent_framework::message::Message;
use anathema::{component::Component, state::State};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::AppMessage;

#[derive(Debug, Default, State)]
pub struct IndexState {}

pub struct Index(pub UnboundedSender<String>, pub UnboundedReceiver<Message>);

impl Component for Index {
    type State = IndexState;

    type Message = AppMessage;

    fn on_event(
            &mut self,
            event: &mut anathema::component::UserEvent<'_>,
            _state: &mut Self::State,
            mut _children: anathema::component::Children<'_, '_>,
            mut context: anathema::component::Context<'_, '_, Self::State>,
        ) {
        match event.name() {
            "user_prompt" => {
                event.stop_propagation();

                let prompt = event.data_checked::<String>().cloned().unwrap_or_default();

                self.0.send(prompt.clone()).ok();
                context.components.by_name("message_history").send(AppMessage::MessageSendToAgent(prompt));
            }
            _ => unreachable!()
        }
    }

    fn on_tick(
            &mut self,
            _state: &mut Self::State,
            mut _children: anathema::component::Children<'_, '_>,
            mut context: anathema::component::Context<'_, '_, Self::State>,
            _dt: std::time::Duration,
        ) {
        if let Ok(message) = self.1.try_recv() {
            let app_message = AppMessage::MessageFromAgent(message);

            context.components.by_name("message_history").send(app_message);
        }
    }
}

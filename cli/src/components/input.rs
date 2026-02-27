use anathema::{component::Component, state::{State, Value}};
use crate::AppMessage;

#[derive(Debug, Default, State)]
pub struct InputState {
    prompt: Value<String>,
}

pub struct Input;

impl Component for Input {
    type State = InputState;

    type Message = AppMessage;

    fn on_event(
            &mut self,
            event: &mut anathema::component::UserEvent<'_>,
            state: &mut Self::State,
            mut _children: anathema::component::Children<'_, '_>,
            mut context: anathema::component::Context<'_, '_, Self::State>,
        ) {
        match event.name() {
            "on_change" => {
                event.stop_propagation();

                let prompt = event.data_checked::<String>().cloned().unwrap_or_default();

                state.prompt.set(prompt);
            }
            "submit" => {
                event.stop_propagation();

                let prompt = state.prompt.to_ref().clone();
                
                context.publish("user_prompt", prompt);
            }
            _ => unreachable!()
        }
    }
}


mod pages;
mod components;

use agent_framework::message::Message;
use anathema::{
    prelude::{Backend, Document, TuiBackend},
    runtime::Runtime,
};
use eyre::{Context, Result};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use crate::{components::{input::{Input, InputState}, message_history::{MessageHistory, MessageHistoryState}}, pages::index::{Index, IndexState}};

pub fn run(user_input_sender: UnboundedSender<String>, agent_receiver: UnboundedReceiver<Message>) -> Result<()> {
    let doc = Document::new("@index");

    let mut backend = TuiBackend::builder()
        .enable_alt_screen()
        .enable_raw_mode()
        .hide_cursor()
        .finish()
        .context("creating anathema backend")?;
    backend.finalize();

    let mut builder = Runtime::builder(doc, &backend);

    bb_anathema_components::register_all(&mut builder)?;

    builder.component("index", "templates/index.aml", Index(user_input_sender, agent_receiver), IndexState::default())?;
    builder.component("message_history", "templates/message_history.aml", MessageHistory, MessageHistoryState::default())?;
    builder.component("input", "templates/input.aml", Input, InputState::default())?;
    builder
        .finish(&mut backend, |runtime, backend| runtime.run(backend))
        .unwrap();

    Ok(())
}

pub enum AppMessage {
    MessageFromAgent(Message),
    MessageSendToAgent(String),
}

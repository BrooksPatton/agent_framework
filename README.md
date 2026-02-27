# AI Agent Framework

The AI Agent is a simple Agent in Rust for creating AI LLM based agents. It assumes use with an OpenAI compatible server.

It has been tested manually with OpenRouter.

## Logging

Set up an environment variable (see below) to one of the following to get detailed logs to the console.

- ERROR
- INFO

Error level will print both info and error messages while info will only display info logs.


## Dev UI

The framework includes an optional anathema CLI tool for using the agent. Each example has the dev UI option that can be launched with `-d`.

## Examples

Check out the examples on how to use the agent. You will need environment variables or to set up a .env file with the following variables:

- OPEN_AI_API_BASE_URL
- OPEN_AI_API_KEY
- AI_MODEL
- LOG_LEVEL

- [Basic Agent](./examples/bare_minimum.rs): This is a very basic agent that starts up the agent to chat with. It has memory, and that's about it.
- [Multiple basic agent](./README.md)

## To-Do

- [x] Basic AI chatbot
- [x] Logging
- [x] Dev UI
- [ ] Tools
  - [ ] Agent can continue calling tools until it's done
  - [ ] Middleware
- [ ] MCP

### Polish

### Agent

- [ ] Allow a /command to quit the app

#### Dev UI

- [ ] User input doesn't have an underline
- [ ] When exiting, also stop agent

## Tasks that this should be able to help with

### Research

- [ ] find places to get * (example: haircut)
- [ ] Find meetups to talk at
- [ ] Find conferences to talk at
- [ ] Find topics to blog about
- [ ] Track what is being talked about by specific individuals

### Assistants

- [ ] Comment on code while Brooks is streaming
- [ ] Help track staying on top of relationships with clients
- [ ] Working backwards through paths to come up with a business flow
- [ ] Tech support
- [ ] Find parts of videos to turn into shorts

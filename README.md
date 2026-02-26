# AI Agent Framework

The AI Agent is a simple Agent in Rust for creating AI LLM based agents. It assumes use with an OpenAI compatible server.

It has been tested manually with OpenRouter.

## Logging

Set up an environment variable (see below) to one of the following to get detailed logs to the console.

- ERROR
- INFO

Error level will print both info and error messages while info will only display info logs.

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
- [ ] Docker
- [ ] Tools
  - [ ] Agent can continue calling tools until it's done
  - [ ] Middleware
- [ ] MCP

### Polish

### Agent

- [ ] Allow a /command to quit the app

#### Dev UI

- [ ] user input doesn't have an underline
- [ ] When exiting, also stop agent

use crate::tools::AgentTool;

pub fn create_random_number_tool() -> AgentTool {
    AgentTool::new()
        .function_name("random_number")
        .function_description("The random number generator tool will generate a random number between the given minimum value and maxium value exclusive. That means if you want a random number between 0 and 10 you must give it 0 and 9 respectively.")
}

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(JsonSchema, Deserialize, Serialize, Debug)]
pub struct ActionPlan {
    pub goal: String,
    pub steps: Vec<ActionStep>,
    pub difficulty: Difficulty,
    pub estimated_minutes: u32
}


#[derive(JsonSchema, Deserialize, Serialize, Debug)]
pub struct ActionStep {
    pub index: u8,
    pub description: String,
    pub tool_hint: Option<String>
}

#[derive(JsonSchema, Deserialize, Serialize, Debug)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard
}
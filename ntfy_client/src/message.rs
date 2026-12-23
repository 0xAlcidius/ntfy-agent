use rand;

#[derive(Clone, Copy)]
pub enum Priority {
    Max = 5,
    High = 4,
    Default = 3,
    Low = 2,
    Min = 1,
}

pub struct Message {
    pub title: String,
    pub priority: Priority,
    pub markdown: bool,
    pub content: String,
}



impl Priority {
    pub fn random() -> Self {
        match rand::random_range(1..=5) {
            5 => Priority::Max,
            4 => Priority::High,
            3 => Priority::Default,
            2 => Priority::Low,
            _ => Priority::Min,
        }
    }
}

impl Default for Message {
    fn default() -> Self {
        Self {
            title: "Default Title".to_string(),
            priority: Priority::random(),
            markdown: true,
            content: "**This is a test message**\nwith a random priority.".to_string(),
        }
    }   
}
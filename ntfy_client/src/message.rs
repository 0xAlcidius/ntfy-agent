use std::str::FromStr;

#[derive(Clone, Copy, Debug)]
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

impl FromStr for Priority {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "5" | "max" => Ok(Self::Max),
            "4" | "high" => Ok(Self::High),
            "3" | "default" => Ok(Self::Default),
            "2" | "low" => Ok(Self::Low),
            "1" | "min" => Ok(Self::Min),
            _ => Err(format!("Invalid Priority: {s}")),
        }
    }
}

impl Default for Message {
    fn default() -> Self {
        Self {
            title: "Default Title".to_string(),
            priority: Priority::random(),
            markdown: false,
            content: "This is a test message\nwith a random priority.".to_string(),
        }
    }
}

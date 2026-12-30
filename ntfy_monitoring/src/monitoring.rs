use std::process::Command;

pub enum Status {
    Success(String),
    Changed(String),
    Failed(String),
}

pub trait Monitoring {
    fn run(&mut self) -> Status;
    fn name(&self) -> &'static str;

    fn command(&self, bin: &str, args: &[&str]) -> Result<String, Status> {
        let output = match Command::new(bin).args(args).output() {
            Ok(out) => out,
            Err(e) => return Err(Status::Failed(e.to_string())),
        };

        if !output.status.success() {
            return Err(Status::Failed(format!(
                "Output status was NOT successful: {}",
                output.status
            )));
        }

        let out = match String::from_utf8(output.stdout) {
            Ok(ok) => ok,
            Err(e) => return Err(Status::Failed(e.to_string())),
        };

        Ok(out)
    }
}

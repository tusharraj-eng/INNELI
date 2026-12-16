use std::collections::VecDeque;

#[derive(Debug, Clone, Default)]
pub struct RuntimeIo {
    input: VecDeque<String>,
    output: Vec<String>,
}

impl RuntimeIo {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn provide_input(&mut self, line: impl Into<String>) {
        self.input.push_back(line.into());
    }

    pub fn extend_input<I, S>(&mut self, lines: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.input.extend(lines.into_iter().map(Into::into));
    }

    pub fn read_line(&mut self) -> Option<String> {
        self.input.pop_front()
    }

    pub fn write_line(&mut self, line: impl Into<String>) {
        self.output.push(line.into());
    }

    pub fn output(&self) -> &[String] {
        &self.output
    }

    pub fn take_output(&mut self) -> Vec<String> {
        std::mem::take(&mut self.output)
    }

    pub fn clear_output(&mut self) {
        self.output.clear();
    }

    pub fn pending_input(&self) -> usize {
        self.input.len()
    }
}

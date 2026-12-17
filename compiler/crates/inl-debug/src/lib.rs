//! Debugger primitives: breakpoints, execution positions and trace events.
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CodeLocation {
    pub function: u32,
    pub block: u32,
    pub instruction: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepMode {
    Continue,
    Into,
    Over,
    Out,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DebugEvent {
    Started,
    BreakpointHit(CodeLocation),
    Step(CodeLocation),
    Returned,
    Failed(String),
}

#[derive(Debug, Clone, Default)]
pub struct Debugger {
    breakpoints: BTreeSet<CodeLocation>,
    mode: StepModeInternal,
    events: Vec<DebugEvent>,
}
#[derive(Debug, Clone, Copy, Default)]
enum StepModeInternal {
    #[default]
    Continue,
    SingleStep,
}
impl Debugger {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add_breakpoint(&mut self, location: CodeLocation) -> bool {
        self.breakpoints.insert(location)
    }
    pub fn remove_breakpoint(&mut self, location: &CodeLocation) -> bool {
        self.breakpoints.remove(location)
    }
    pub fn breakpoints(&self) -> impl Iterator<Item = &CodeLocation> {
        self.breakpoints.iter()
    }
    pub fn step_once(&mut self) {
        self.mode = StepModeInternal::SingleStep;
    }
    pub fn should_pause(&self, location: CodeLocation) -> bool {
        self.breakpoints.contains(&location) || matches!(self.mode, StepModeInternal::SingleStep)
    }
    pub fn record_position(&mut self, location: CodeLocation) -> bool {
        let breakpoint = self.breakpoints.contains(&location);
        if breakpoint {
            self.events.push(DebugEvent::BreakpointHit(location));
        } else if matches!(self.mode, StepModeInternal::SingleStep) {
            self.events.push(DebugEvent::Step(location));
        }
        self.mode = StepModeInternal::Continue;
        breakpoint
            || self
                .events
                .last()
                .is_some_and(|e| matches!(e, DebugEvent::Step(_)))
    }
    pub fn record(&mut self, event: DebugEvent) {
        self.events.push(event);
    }
    pub fn events(&self) -> &[DebugEvent] {
        &self.events
    }
    pub fn take_events(&mut self) -> Vec<DebugEvent> {
        std::mem::take(&mut self.events)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn loc(i: u32) -> CodeLocation {
        CodeLocation {
            function: 0,
            block: 0,
            instruction: i,
        }
    }
    #[test]
    fn breakpoint_lifecycle() {
        let mut d = Debugger::new();
        assert!(d.add_breakpoint(loc(2)));
        assert!(d.should_pause(loc(2)));
        assert!(d.remove_breakpoint(&loc(2)));
        assert!(!d.should_pause(loc(2)));
    }
    #[test]
    fn single_step_records_event() {
        let mut d = Debugger::new();
        d.step_once();
        assert!(d.record_position(loc(1)));
        assert!(matches!(d.events()[0], DebugEvent::Step(_)));
    }
}

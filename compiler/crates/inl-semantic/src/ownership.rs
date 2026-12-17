//! Ownership and borrowing analysis primitives. This is a conservative foundation;
//! source-level borrow checking is not wired into the parser/type checker yet.
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorrowKind {
    Shared,
    Mutable,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnershipState {
    Available,
    Moved,
    SharedBorrows(usize),
    MutablyBorrowed,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnershipError {
    UnknownValue(String),
    UseAfterMove(String),
    AlreadyBorrowed(String),
    CannotMoveWhileBorrowed(String),
    BorrowNotActive(String),
}
impl std::fmt::Display for OwnershipError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownValue(n) => write!(f, "unknown value '{n}'"),
            Self::UseAfterMove(n) => write!(f, "value '{n}' was already moved"),
            Self::AlreadyBorrowed(n) => write!(f, "value '{n}' is already borrowed incompatibly"),
            Self::CannotMoveWhileBorrowed(n) => write!(f, "cannot move '{n}' while it is borrowed"),
            Self::BorrowNotActive(n) => write!(f, "no active borrow exists for '{n}'"),
        }
    }
}
impl std::error::Error for OwnershipError {}

#[derive(Debug, Clone, Default)]
pub struct OwnershipTracker {
    states: HashMap<String, OwnershipState>,
}
impl OwnershipTracker {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn declare(&mut self, name: impl Into<String>) {
        self.states.insert(name.into(), OwnershipState::Available);
    }
    pub fn state(&self, name: &str) -> Option<&OwnershipState> {
        self.states.get(name)
    }
    pub fn read(&self, name: &str) -> Result<(), OwnershipError> {
        match self.states.get(name) {
            None => Err(OwnershipError::UnknownValue(name.into())),
            Some(OwnershipState::Moved) => Err(OwnershipError::UseAfterMove(name.into())),
            Some(
                OwnershipState::Available
                | OwnershipState::SharedBorrows(_)
                | OwnershipState::MutablyBorrowed,
            ) => Ok(()),
        }
    }
    pub fn move_value(&mut self, name: &str) -> Result<(), OwnershipError> {
        self.read(name)?;
        match self.states.get(name) {
            Some(OwnershipState::Available) => {
                self.states.insert(name.into(), OwnershipState::Moved);
                Ok(())
            }
            _ => Err(OwnershipError::CannotMoveWhileBorrowed(name.into())),
        }
    }
    pub fn borrow(&mut self, name: &str, kind: BorrowKind) -> Result<(), OwnershipError> {
        self.read(name)?;
        let next = match (self.states.get(name), kind) {
            (Some(OwnershipState::Available), BorrowKind::Shared) => {
                OwnershipState::SharedBorrows(1)
            }
            (Some(OwnershipState::SharedBorrows(count)), BorrowKind::Shared) => {
                OwnershipState::SharedBorrows(count + 1)
            }
            (Some(OwnershipState::Available), BorrowKind::Mutable) => {
                OwnershipState::MutablyBorrowed
            }
            _ => return Err(OwnershipError::AlreadyBorrowed(name.into())),
        };
        self.states.insert(name.into(), next);
        Ok(())
    }
    pub fn end_borrow(&mut self, name: &str, kind: BorrowKind) -> Result<(), OwnershipError> {
        let next = match (self.states.get(name), kind) {
            (Some(OwnershipState::SharedBorrows(1)), BorrowKind::Shared) => {
                OwnershipState::Available
            }
            (Some(OwnershipState::SharedBorrows(count)), BorrowKind::Shared) if *count > 1 => {
                OwnershipState::SharedBorrows(count - 1)
            }
            (Some(OwnershipState::MutablyBorrowed), BorrowKind::Mutable) => {
                OwnershipState::Available
            }
            (None, _) => return Err(OwnershipError::UnknownValue(name.into())),
            _ => return Err(OwnershipError::BorrowNotActive(name.into())),
        };
        self.states.insert(name.into(), next);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prevents_use_after_move() {
        let mut tracker = OwnershipTracker::new();
        tracker.declare("item");
        tracker.move_value("item").unwrap();
        assert_eq!(
            tracker.read("item"),
            Err(OwnershipError::UseAfterMove("item".into()))
        );
    }
    #[test]
    fn permits_multiple_shared_borrows_but_not_mutable_overlap() {
        let mut tracker = OwnershipTracker::new();
        tracker.declare("item");
        tracker.borrow("item", BorrowKind::Shared).unwrap();
        tracker.borrow("item", BorrowKind::Shared).unwrap();
        assert!(tracker.borrow("item", BorrowKind::Mutable).is_err());
        tracker.end_borrow("item", BorrowKind::Shared).unwrap();
        tracker.end_borrow("item", BorrowKind::Shared).unwrap();
        tracker.borrow("item", BorrowKind::Mutable).unwrap();
        tracker.end_borrow("item", BorrowKind::Mutable).unwrap();
    }
    #[test]
    fn cannot_move_borrowed_value() {
        let mut tracker = OwnershipTracker::new();
        tracker.declare("x");
        tracker.borrow("x", BorrowKind::Shared).unwrap();
        assert!(matches!(
            tracker.move_value("x"),
            Err(OwnershipError::CannotMoveWhileBorrowed(_))
        ));
    }
}

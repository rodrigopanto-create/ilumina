//! Undo/Redo history management.
//!
//! Maintains a stack of canvas snapshots for fast undo/redo operations
//! without frustration or lag.

#![allow(dead_code)]

use std::collections::VecDeque;

/// A snapshot of the canvas state (RGBA buffer).
#[derive(Clone)]
pub struct HistoryEntry {
    buffer: Vec<u8>,
    width: usize,
    height: usize,
}

impl HistoryEntry {
    /// Create a new history entry from a buffer.
    pub fn new(buffer: Vec<u8>, width: usize, height: usize) -> Self {
        Self {
            buffer,
            width,
            height,
        }
    }

    /// Get the buffer data.
    pub fn buffer(&self) -> &[u8] {
        &self.buffer
    }

    /// Get buffer dimensions.
    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }
}

/// Manages undo/redo operations with a fixed history size limit.
pub struct UndoStack {
    past: VecDeque<HistoryEntry>,
    future: VecDeque<HistoryEntry>,
    max_size: usize,
}

impl UndoStack {
    /// Create a new undo stack with a maximum size (default: 50 snapshots).
    pub fn new(max_size: usize) -> Self {
        Self {
            past: VecDeque::with_capacity(max_size),
            future: VecDeque::new(),
            max_size,
        }
    }

    /// Push a new state onto the undo stack.
    /// This clears the redo (future) stack.
    pub fn push(&mut self, entry: HistoryEntry) {
        self.past.push_back(entry);
        self.future.clear();

        // Remove oldest entries if we exceed max size
        if self.past.len() > self.max_size {
            self.past.pop_front();
        }
    }

    /// Undo to the previous state. Returns the previous entry if available.
    pub fn undo(&mut self) -> Option<HistoryEntry> {
        if let Some(current) = self.past.pop_back() {
            self.future.push_front(current);
            self.past.back().cloned()
        } else {
            None
        }
    }

    /// Redo to the next state. Returns the next entry if available.
    pub fn redo(&mut self) -> Option<HistoryEntry> {
        if let Some(next) = self.future.pop_front() {
            let current = self.past.back().cloned();
            self.past.push_back(next);
            current
        } else {
            None
        }
    }

    /// Check if undo is available.
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    /// Check if redo is available.
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// Clear all history.
    pub fn clear(&mut self) {
        self.past.clear();
        self.future.clear();
    }

    /// Get the current size of the undo stack.
    pub fn size(&self) -> usize {
        self.past.len()
    }

    /// Get the current state (last in past stack).
    pub fn current(&self) -> Option<&HistoryEntry> {
        self.past.back()
    }
}

impl Default for UndoStack {
    fn default() -> Self {
        Self::new(50)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_and_undo() {
        let mut stack = UndoStack::new(10);
        let entry1 = HistoryEntry::new(vec![1, 2, 3, 4], 2, 2);
        let entry2 = HistoryEntry::new(vec![5, 6, 7, 8], 2, 2);

        stack.push(entry1.clone());
        stack.push(entry2.clone());

        assert_eq!(stack.size(), 2);
        assert!(stack.can_undo());

        let prev = stack.undo();
        assert!(prev.is_some());
        assert_eq!(stack.size(), 1);
    }

    #[test]
    fn test_undo_redo() {
        let mut stack = UndoStack::new(10);
        let entry1 = HistoryEntry::new(vec![1, 2, 3, 4], 2, 2);
        let entry2 = HistoryEntry::new(vec![5, 6, 7, 8], 2, 2);

        stack.push(entry1);
        stack.push(entry2);

        stack.undo();
        assert!(stack.can_redo());

        stack.redo();
        assert!(!stack.can_redo());
    }

    #[test]
    fn test_max_size_enforcement() {
        let mut stack = UndoStack::new(3);
        for i in 0..5 {
            let entry = HistoryEntry::new(vec![i], 1, 1);
            stack.push(entry);
        }

        assert_eq!(stack.size(), 3);
    }

    #[test]
    fn test_clear() {
        let mut stack = UndoStack::new(10);
        stack.push(HistoryEntry::new(vec![1, 2], 1, 2));
        stack.clear();
        assert!(!stack.can_undo());
        assert_eq!(stack.size(), 0);
    }
}

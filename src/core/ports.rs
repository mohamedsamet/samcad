//! Port trait definitions (the boundaries of the hexagon).

use crate::core::document::{Document, Point};
use crate::core::model::Tool;

/// Driving port (inbound): what a caller, such as the UI, may ask the
/// application to do.
///
/// Implemented by an application use case, never by an adapter.
pub trait WindowUseCase {
    fn minimize(&self);
    fn close(&self);
}

/// Driving port for tool selection.
pub trait ToolUseCase {
    fn select(&self, tool: Tool);
    fn deselect(&self);
    fn selected(&self) -> Option<Tool>;
}

/// Driving port for editing the drawing.
pub trait DrawingUseCase {
    /// Adds a point to the document.
    fn add_point(&self, point: Point);

    /// Visits every point without allocating a snapshot.
    ///
    /// This keeps painting allocation-free even as the document grows.
    fn for_each_point(&self, visit: &mut dyn FnMut(&Point));

    /// Removes every entity and clears the undo/redo history.
    fn clear(&self);

    /// Replaces the whole document without recording undoable commands.
    ///
    /// Used when loading a file: the loaded geometry is the new saved baseline,
    /// so it must not be possible to undo it point by point.
    fn replace_document(&self, document: Document);

    /// Undo the last operation.
    fn undo(&self) -> bool;

    /// Redo the last undone operation.
    fn redo(&self) -> bool;

    /// Whether the drawing has changes that have not been saved yet.
    fn is_dirty(&self) -> bool;

    /// Mark the current drawing state as saved.
    fn mark_saved(&self);

    /// Can undo?
    fn can_undo(&self) -> bool;

    /// Can redo?
    fn can_redo(&self) -> bool;
}

/// Driven port (outbound): a capability the application needs from the
/// outside world.
///
/// Implemented by an adapter; the core only knows this trait.
pub trait WindowActions {
    fn minimize(&self);
    fn close(&self);
}

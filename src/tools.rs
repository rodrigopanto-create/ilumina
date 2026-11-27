//! Tools available in Ilumina.
//!
//! Defines the drawing and manipulation tools: Brush, Eraser, Bucket Fill, etc.

#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    /// Paint brush tool.
    Brush,
    /// Eraser tool (paints white).
    Eraser,
    /// Bucket fill tool (flood fill).
    Bucket,
    /// Color picker tool (select color from canvas).
    Picker,
}

impl Tool {
    /// Get all available tools in order.
    pub const ALL: &'static [Tool] = &[Tool::Brush, Tool::Eraser, Tool::Bucket, Tool::Picker];

    /// Get a human-readable name for the tool.
    pub fn name(self) -> &'static str {
        match self {
            Tool::Brush => "🎨 Brush",
            Tool::Eraser => "🧹 Eraser",
            Tool::Bucket => "🪣 Bucket",
            Tool::Picker => "🎯 Picker",
        }
    }

    /// Get emoji icon for the tool.
    pub fn emoji(self) -> &'static str {
        match self {
            Tool::Brush => "🎨",
            Tool::Eraser => "🧹",
            Tool::Bucket => "🪣",
            Tool::Picker => "🎯",
        }
    }
}

impl Default for Tool {
    fn default() -> Self {
        Tool::Brush
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_all_count() {
        assert_eq!(Tool::ALL.len(), 4);
    }

    #[test]
    fn test_tool_names() {
        assert_eq!(Tool::Brush.name(), "🎨 Brush");
        assert_eq!(Tool::Eraser.name(), "🧹 Eraser");
    }

    #[test]
    fn test_default_tool() {
        assert_eq!(Tool::default(), Tool::Brush);
    }
}

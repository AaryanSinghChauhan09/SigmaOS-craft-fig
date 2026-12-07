#![forbid(unsafe_code)]
//! Craft Figma-style component frame and auto-layout engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FigError {
    #[error("frame not found: {0}")]
    FrameNotFound(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutDirection {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FigFrame {
    pub id: String,
    pub direction: LayoutDirection,
    pub gap_px: u32,
    pub children: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FigPage {
    pub frames: Vec<FigFrame>,
}

impl FigPage {
    pub fn add_frame(&mut self, id: impl Into<String>, direction: LayoutDirection, gap_px: u32) {
        self.frames.push(FigFrame {
            id: id.into(),
            direction,
            gap_px,
            children: Vec::new(),
        });
    }

    pub fn append_child(
        &mut self,
        frame_id: &str,
        child: impl Into<String>,
    ) -> Result<(), FigError> {
        let frame = self
            .frames
            .iter_mut()
            .find(|f| f.id == frame_id)
            .ok_or_else(|| FigError::FrameNotFound(frame_id.to_string()))?;
        frame.children.push(child.into());
        Ok(())
    }

    pub fn to_css_flex(&self, frame_id: &str) -> Result<String, FigError> {
        let frame = self
            .frames
            .iter()
            .find(|f| f.id == frame_id)
            .ok_or_else(|| FigError::FrameNotFound(frame_id.to_string()))?;
        let dir = match frame.direction {
            LayoutDirection::Horizontal => "row",
            LayoutDirection::Vertical => "column",
        };
        Ok(format!(
            "display: flex; flex-direction: {dir}; gap: {}px;",
            frame.gap_px
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fig_frame_flex_export_aaa() {
        // Arrange
        let mut page = FigPage::default();
        page.add_frame("nav", LayoutDirection::Horizontal, 12);
        page.append_child("nav", "logo").unwrap();

        // Act
        let css = page.to_css_flex("nav").unwrap();

        // Assert
        assert_eq!(css, "display: flex; flex-direction: row; gap: 12px;");
    }

    #[test]
    fn test_missing_frame_fails_fast_aaa() {
        // Arrange
        let mut page = FigPage::default();

        // Act
        let res = page.append_child("missing", "btn");

        // Assert
        assert_eq!(res, Err(FigError::FrameNotFound("missing".into())));
    }
}

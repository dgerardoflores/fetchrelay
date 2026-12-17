//! The desktop flow editor and its transient run results.

use iced::widget::text_editor::Content;
use tokio_util::sync::CancellationToken;

pub struct FlowState {
    pub session: String,
    pub collection_id: String,
    pub editor: Content,
    pub running: Option<(String, CancellationToken)>,
    pub results: Vec<FlowResult>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct FlowResult {
    pub name: String,
    pub status: u16,
    pub passed: bool,
    pub detail: Option<String>,
}

impl Drop for FlowState {
    fn drop(&mut self) {
        if let Some((_, token)) = &self.running {
            token.cancel();
        }
    }
}

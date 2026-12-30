use crate::domain::models::{ShortcutBackendStatus, ShortcutBindings};
use crate::shared::errors::AppError;
use async_trait::async_trait;

#[async_trait]
pub trait GlobalShortcutProvider: Send + Sync {
    async fn sync_bindings(
        &self,
        bindings: &ShortcutBindings,
        gnome_consent: bool,
    ) -> Result<ShortcutBackendStatus, AppError>;

    async fn unregister_all(&self) -> Result<(), AppError>;

    async fn status(
        &self,
        bindings: &ShortcutBindings,
        gnome_consent: bool,
    ) -> ShortcutBackendStatus;
}

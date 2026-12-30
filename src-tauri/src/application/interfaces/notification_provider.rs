use crate::shared::errors::AppError;

pub trait NotificationProvider: Send + Sync {
    fn notify(&self, title: &str, body: &str) -> Result<(), AppError>;
}

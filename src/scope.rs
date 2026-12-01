use crate::ModelRef;
use std::future::Future;

tokio::task_local! {
    static ENABLED: bool;
    static CAUSER: Option<ModelRef>;
}

/// Suppress manual logs and observers in this future without suppressing other model listeners.
/// Nested calls, errors, panics and cancellation restore the enclosing task's setting.
pub async fn without_logging<F: Future>(future: F) -> F::Output {
    ENABLED.scope(false, future).await
}

/// Attribute manual logs and model events in this future to an actor (or explicitly nobody).
/// The override is task-local; unrelated concurrent futures and requests do not inherit it.
pub async fn with_causer<F: Future>(causer: Option<ModelRef>, future: F) -> F::Output {
    CAUSER.scope(causer, future).await
}

pub(crate) fn enabled() -> bool {
    ENABLED.try_with(|enabled| *enabled).unwrap_or(true)
}

pub(crate) fn causer() -> Option<Option<ModelRef>> {
    CAUSER.try_with(Clone::clone).ok()
}

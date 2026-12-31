
use leptos::prelude::*;

#[derive(Clone)]
pub struct Toast {
    pub(crate) toasts: RwSignal<Vec<ToastData>>,
    pub(crate) duration: u32,
}

impl Toast {
    pub(crate) fn new(duration: u32) -> Self {
        Self {
            toasts: RwSignal::new(Vec::new()),
            duration,
        }
    }

    fn push(
        &self,
        kind: ToastKind,
        message: String,
        duration: Option<u32>,
        description: Option<String>,
    ) {
        let toasts = self.toasts;
        let id = toasts.with_untracked(|list| {
            list.iter().map(|toast| toast.id).max().unwrap_or(0) + 1
        });

        let duration = duration.unwrap_or(self.duration);

        toasts.update(|list| {
            list.push(ToastData {
                id,
                kind,
                message,
                description,
            });
        });

        set_timeout(
            move || {
                toasts.try_update(|list| {
                    list.retain(|toast| toast.id != id);
                });
            },
            std::time::Duration::from_millis(duration as u64),
        );
    }

    pub(crate) fn dismiss(&self, id: u64) {
        self.toasts.update(|list| {
            list.retain(|toast| toast.id != id);
        });
    }
}

pub mod api {
    use super::*;

    pub fn success(message: impl Into<String>) -> ToastBuilder {
        ToastBuilder::new(ToastKind::Success, message)
    }

    pub fn error(message: impl Into<String>) -> ToastBuilder {
        ToastBuilder::new(ToastKind::Error, message)
    }

    pub fn warning(message: impl Into<String>) -> ToastBuilder {
        ToastBuilder::new(ToastKind::Warning, message)
    }

    pub fn info(message: impl Into<String>) -> ToastBuilder {
        ToastBuilder::new(ToastKind::Info, message)
    }
}

pub struct ToastBuilder {
    toast: Toast,
    kind: ToastKind,
    message: String,
    duration: Option<u32>,
    description: Option<String>,
}

impl ToastBuilder {
    fn new(kind: ToastKind, message: impl Into<String>) -> Self {
        Self {
            toast: expect_context::<Toast>(),
            kind,
            message: message.into(),
            duration: None,
            description: None,
        }
    }

    pub fn duration(mut self, duration: u32) -> Self {
        self.duration = Some(duration);
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl Drop for ToastBuilder {
    fn drop(&mut self) {
        self.toast.push(
            self.kind,
            self.message.clone(),
            self.duration,
            self.description.clone(),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum ToastKind {
    Success,
    Error,
    Warning,
    Info,
}

impl ToastKind {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
        }
    }
}

#[derive(Clone)]
pub(crate) struct ToastData {
    pub id: u64,
    pub kind: ToastKind,
    pub message: String,
    pub description: Option<String>,
}

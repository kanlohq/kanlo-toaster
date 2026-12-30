use leptos::prelude::*;

#[derive(Clone)]
pub struct Toast {
    pub(crate) toasts: RwSignal<Vec<ToastData>>,
}

impl Toast {
    pub(crate) fn new() -> Self {
        Self {
            toasts: RwSignal::new(Vec::new()),
        }
    }

    pub(crate) fn success(&self, message: impl Into<String>) {
        self.push(ToastKind::Success, message);
    }

    pub(crate) fn error(&self, message: impl Into<String>) {
        self.push(ToastKind::Error, message);
    }

    pub(crate) fn warning(&self, message: impl Into<String>) {
        self.push(ToastKind::Warning, message);
    }

    pub(crate) fn info(&self, message: impl Into<String>) {
        self.push(ToastKind::Info, message);
    }

    fn push(&self, kind: ToastKind, message: impl Into<String>) {
        self.toasts.update(|toasts| {
            let id = toasts.last().map_or(1, |toast| toast.id + 1);

            toasts.push(ToastData {
                id,
                kind,
                message: message.into(),
            });
        });
    }
}

pub mod api {
    use super::*;

    pub fn success(message: impl Into<String>) {
        expect_context::<Toast>().success(message);
    }

    pub fn error(message: impl Into<String>) {
        expect_context::<Toast>().error(message);
    }

    pub fn warning(message: impl Into<String>) {
        expect_context::<Toast>().warning(message);
    }

    pub fn info(message: impl Into<String>) {
        expect_context::<Toast>().info(message);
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
}
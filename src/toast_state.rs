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
        let toasts = self.toasts;
        let id = toasts.with_untracked(|list| list.last().map_or(1, |t| t.id + 1));

        toasts.update(|list| {
            list.push(ToastData {
                id,
                kind,
                message: message.into(),
            });
        });

        set_timeout(
            move || {
                toasts.try_update(|list| list.retain(|t| t.id != id));
            },
            std::time::Duration::from_millis(self.duration as u64),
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

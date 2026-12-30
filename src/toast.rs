use leptos::prelude::*;

#[derive(Clone)]
pub struct Toast {
    pub(crate) toasts: RwSignal<Vec<ToastData>>,
}

impl Toast {
    pub fn new() -> Self {
        Self {
            toasts: RwSignal::new(Vec::new()),
        }
    }

    pub fn success(&self, message: impl Into<String>) {
        self.push(ToastKind::Success, message);
    }

    pub fn error(&self, message: impl Into<String>) {
        self.push(ToastKind::Error, message);
    }

    pub fn warning(&self, message: impl Into<String>) {
        self.push(ToastKind::Warning, message);
    }

    pub fn info(&self, message: impl Into<String>) {
        self.push(ToastKind::Info, message);
    }

    fn push(&self, kind: ToastKind, message: impl Into<String>) {
        web_sys::console::log_1(&"Toast::push called".into());

        self.toasts.update(|toasts| {
            let id = toasts.last().map_or(1, |toast| toast.id + 1);

            toasts.push(ToastData {
                id,
                kind,
                message: message.into(),
            });
        });

        web_sys::console::log_1(&format!("Toast count: {}", self.toasts.get().len()).into());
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

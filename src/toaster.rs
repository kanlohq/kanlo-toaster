use leptos::prelude::*;

use crate::toast_state::{Toast, ToastData, ToastKind};

pub struct ToasterOptions {
    pub position: ToastPosition,
}

impl Default for ToasterOptions {
    fn default() -> Self {
        Self {
            position: ToastPosition::TopRight,
        }
    }
}

pub enum ToastPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl ToastPosition {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::TopLeft => "top-left",
            Self::TopCenter => "top-center",
            Self::TopRight => "top-right",
            Self::BottomLeft => "bottom-left",
            Self::BottomCenter => "bottom-center",
            Self::BottomRight => "bottom-right",
        }
    }
}

#[component]
pub fn Toaster(
    children: Children,
    #[prop(default = ToasterOptions::default())] options: ToasterOptions,
) -> impl IntoView {
    const TOASTER_CSS: &str = include_str!("kanlo-toaster.css");

    let toast = Toast::new();
    let toasts = toast.toasts;

    provide_context(toast);

    let children = children();

    view! {
        <>
            <style>{TOASTER_CSS}</style>

            {children}

            <div
                id="kanlo-toaster"
                class="kanlo-toaster"
                data-position=options.position.as_str()
                aria-live="polite"
                aria-atomic="false"
            >
                <For
                    each=move || toasts.get()
                    key=|toast| toast.id
                    children=|toast: ToastData| {
                        let (icon, kind) = match toast.kind {
                            ToastKind::Success => ("✓", "success"),
                            ToastKind::Error => ("✕", "error"),
                            ToastKind::Warning => ("!", "warning"),
                            ToastKind::Info => ("i", "info"),
                        };

                        view! {
                            <div
                                class="kanlo-toast"
                                role="status"
                                data-toast-id=toast.id
                                data-kind=kind
                            >
                                <span aria-hidden="true">
                                    {icon}
                                </span>

                                {toast.message}
                            </div>
                        }
                    }
                />
            </div>
        </>
    }
}

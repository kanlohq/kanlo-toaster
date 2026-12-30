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
            Self::TopRight => "top-right",
            Self::TopCenter => "top-center",
            Self::TopLeft => "top-left",
            Self::BottomRight => "bottom-right",
            Self::BottomCenter => "bottom-center",
            Self::BottomLeft => "bottom-left",
        }
    }
}

#[component]
pub fn Toaster(
    children: Children,
    #[prop(default = ToasterOptions::default())] options: ToasterOptions,
) -> impl IntoView {
    let toast = Toast::new();
    let toasts = toast.toasts;

    provide_context(toast);

    let children = children();

    view! {
        <>
            <style>
                "
                @keyframes kanlo-toast-in {
                    from {
                        opacity: 0;
                        transform: translateY(-100%);
                    }
                    to {
                        opacity: 1;
                        transform: translateY(0);
                    }
                }
                
                @media (prefers-reduced-motion: reduce) {
                    .kanlo-toast {
                        animation: none !important;
                    }
                }
                "
            </style>
            {children}

            <div
                id="kanlo-toaster"
                class="kanlo-toaster"
                data-position=options.position.as_str()
                aria-live="polite"
                aria-atomic="false"
                style="
                position: fixed;
                top: 24px;
                right: 24px;
                z-index: 9999;
                display: flex;
                flex-direction: column;
                gap: 14px;
                width: min(356px, calc(100vw - 32px));
                pointer-events: none;
                "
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
                                style="
                                display: flex;
                                align-items: center;
                                gap: 8px;
                                padding: 16px;
                                background: var(--popover, #fff);
                                color: var(--popover-foreground, #171717);
                                border: 1px solid var(--border, #ededed);
                                border-radius: 8px;
                                box-shadow: 0 4px 12px rgb(0 0 0 / 0.1);
                                font-size: 13px;
                                font-weight: 500;
                                line-height: 1.5;
                                pointer-events: auto;
                                animation: kanlo-toast-in 0.4s ease;
                                "
                            >
                                <span
                                    aria-hidden="true"
                                    style="
                                    display: grid;
                                    place-items: center;
                                    flex: none;
                                    width: 16px;
                                    height: 16px;
                                    border-radius: 50%;
                                    background: currentColor;
                                    color: var(--popover, #fff);
                                    font-size: 10px;
                                    font-weight: 700;
                                    "
                                >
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

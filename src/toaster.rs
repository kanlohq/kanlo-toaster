use lepticons::{Icon, LucideGlyph};
use leptos::prelude::*;

use crate::toast_state::{Toast, ToastData, ToastKind};

pub struct ToasterOptions {
    pub position: ToastPosition,
    pub duration: u32,
    pub close_button: bool,
}

impl Default for ToasterOptions {
    fn default() -> Self {
        Self {
            position: ToastPosition::TopRight,
            duration: 3000,
            close_button: true,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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

    let toast = Toast::new(options.duration);
    let toasts = toast.toasts;
    let dismiss = toast.clone();
    let close_button = options.close_button;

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
                    children=move |toast: ToastData| {
                        let dismiss = dismiss.clone();
                        let id = toast.id;
                        let (icon, kind) = match toast.kind {
                            ToastKind::Success => {
                                (

                                    view! { <Icon glyph=LucideGlyph::Check /> },
                                    "success",
                                )
                            }
                            ToastKind::Error => (view! { <Icon glyph=LucideGlyph::ExclamationMark /> }, "error"),
                            ToastKind::Warning => {
                                (
                                    view! { <Icon glyph=LucideGlyph::TriangleExclamationPoint /> },
                                    "warning",
                                )
                            }
                            ToastKind::Info => (view! { <Icon glyph=LucideGlyph::Info /> }, "info"),
                        };
                        let close = if close_button {
                            let dismiss = dismiss.clone();
                            Some(

                                view! {
                                    <button
                                        type="button"
                                        class="kanlo-toast-close"
                                        aria-label="Dismiss notification"
                                        on:click=move |_| dismiss.dismiss(id)
                                    >
                                        <Icon glyph=LucideGlyph::X />
                                    </button>
                                },
                            )
                        } else {
                            None
                        };

                        view! {
                            <div class="kanlo-toast" role="status" data-toast-id=id data-kind=kind>
                                {close}

                                <span aria-hidden="true" class="kanlo-toast-icon">
                                    {icon}
                                </span>

                                <div class="kanlo-toast-content">
                                    {toast.message}

                                    {toast.description.clone().map(|description| view! {
                                        <span class="kanlo-toast-description">{description}</span>
                                    })}
                                </div>
                            </div>
                        }
                    }
                />
            </div>
        </>
    }
}

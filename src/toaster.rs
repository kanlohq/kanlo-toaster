use leptos::prelude::*;

use crate::toast_state::{Toast, ToastData};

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
    TopRight,
}

impl ToastPosition {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::TopRight => "top-right",
        }
    }
}

#[component]
pub fn Toaster(
    children: Children,
    #[prop(default = ToasterOptions::default())]
    options: ToasterOptions,
) -> impl IntoView {
    let toast = Toast::new();
    let toasts = toast.toasts;

    provide_context(toast);

    let children = children();

    view! {
        <>
            {children}

            <div
                id="kanlo-toaster"
                class="kanlo-toaster"
                data-position=options.position.as_str()
                aria-live="polite"
                aria-atomic="false"
            >
                {move || {
                    toasts.get()
                        .into_iter()
                        .map(|toast: ToastData| {
                            let class = format!(
                                "kanlo-toast kanlo-toast--{}",
                                toast.kind.as_str()
                            );

                            view! {
                                <div
                                    class=class
                                    role="status"
                                    data-toast-id=toast.id
                                >
                                    {toast.message}
                                </div>
                            }
                        })
                        .collect_view()
                }}
            </div>
        </>
    }
}
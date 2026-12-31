use leptos::prelude::*;
use kanlo_toaster::{toast, Toaster, ToasterOptions, ToastPosition};
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Toaster options=ToasterOptions {
            duration: 100000,
            position: kanlo_toaster::ToastPosition::TopRight,
            close_button: true,
        }>
            <Stylesheet id="leptos" href="/pkg/demo.css" />
            <Title text="Kanlo Toaster Playground" />

            <Router>
                <main>
                    <Routes fallback=|| "Page not found.".into_view()>
                        <Route path=StaticSegment("") view=HomePage />
                    </Routes>
                </main>
            </Router>
        </Toaster>
    }
}


#[derive(Clone, Copy, PartialEq)]
enum DemoKind {
    Success,
    Error,
    Warning,
    Info,
}

impl DemoKind {
    fn name(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Success => "Success",
            Self::Error => "Error",
            Self::Warning => "Warning",
            Self::Info => "Info",
        }
    }
}

#[derive(Clone)]
struct DemoConfig {
    kind: DemoKind,
    message: String,
    duration: Option<u32>,
    description: String,
    position: ToastPosition
}

impl Default for DemoConfig {
    fn default() -> Self {
        Self {
            kind: DemoKind::Success,
            message: "Changes saved successfully!".into(),
            duration: None,
            description: String::new(),
            position: ToastPosition::TopRight,
        }
    }
}

fn generate_code(config: &DemoConfig) -> String {
    let mut code = format!(
        "toast::{}({:?})",
        config.kind.name(),
        config.message
    );

    if let Some(duration) = config.duration {
        code.push_str(&format!("\n    .duration({duration})"));
    }

    if !config.description.is_empty() {
        code.push_str(&format!(
            "\n    .description({:?})",
            config.description
        ));
    }

    code.push(';');
    code
}

fn fire_demo(config: DemoConfig) {
    let message = config.message;
    let description = config.description;
    let duration = config.duration;

    match config.kind {
        DemoKind::Success => {
            let builder = toast::success(message);
            let builder = if let Some(duration) = duration {
                builder.duration(duration)
            } else {
                builder
            };

            if !description.is_empty() {
                builder.description(description);
            }
        }
        DemoKind::Error => {
            let builder = toast::error(message);
            let builder = if let Some(duration) = duration {
                builder.duration(duration)
            } else {
                builder
            };

            if !description.is_empty() {
                builder.description(description);
            }
        }
        DemoKind::Warning => {
            let builder = toast::warning(message);
            let builder = if let Some(duration) = duration {
                builder.duration(duration)
            } else {
                builder
            };

            if !description.is_empty() {
                builder.description(description);
            }
        }
        DemoKind::Info => {
            let builder = toast::info(message);
            let builder = if let Some(duration) = duration {
                builder.duration(duration)
            } else {
                builder
            };

            if !description.is_empty() {
                builder.description(description);
            }
        }
    }
}

#[component]
fn HomePage() -> impl IntoView {
    let config = RwSignal::new(DemoConfig::default());

    view! {
        <div class="playground">
            <header class="playground-header">
                <div>
                    <div class="playground-eyebrow">"KANLO / OPEN SOURCE"</div>
                    <h1>"Toaster Playground"</h1>
                    <p>"Configure, preview and explore the Kanlo Toaster API."</p>
                </div>
                <span class="playground-version">"Interactive Demo"</span>
            </header>

            <div class="playground-grid">
                <section class="playground-panel">
                    <div class="panel-heading">
                        <div>
                            <h2>"Configuration"</h2>
                            <p>"Customize your toast."</p>
                        </div>
                    </div>

                    <div class="control-group">
                        <label>"Position"</label>

                        <div class="kind-selector">
                            <For
                                each=|| {
                                    vec![
                                        ToastPosition::TopLeft,
                                        ToastPosition::TopCenter,
                                        ToastPosition::TopRight,
                                        ToastPosition::BottomLeft,
                                        ToastPosition::BottomCenter,
                                        ToastPosition::BottomRight,
                                    ]
                                }
                                key=|position| position.as_str()
                                children=move |position| {
                                    let label = match position {
                                        ToastPosition::TopLeft => "Top Left",
                                        ToastPosition::TopCenter => "Top Center",
                                        ToastPosition::TopRight => "Top Right",
                                        ToastPosition::BottomLeft => "Bottom Left",
                                        ToastPosition::BottomCenter => "Bottom Center",
                                        ToastPosition::BottomRight => "Bottom Right",
                                    };

                                    view! {
                                        <button
                                            type="button"
                                            class:active=move || config.get().position == position
                                            on:click=move |_| {
                                                config.update(|c| c.position = position);
                                                if let Some(toaster) = document()
                                                    .get_element_by_id("kanlo-toaster")
                                                {
                                                    let _ = toaster
                                                        .set_attribute("data-position", position.as_str());
                                                }
                                            }
                                        >
                                            {label}
                                        </button>
                                    }
                                }
                            />
                        </div>
                    </div>

                    <div class="control-group">
                        <label>"Toast type"</label>
                        <div class="kind-selector">
                            <For
                                each=|| {
                                    vec![
                                        DemoKind::Success,
                                        DemoKind::Error,
                                        DemoKind::Warning,
                                        DemoKind::Info,
                                    ]
                                }
                                key=|kind| kind.name()
                                children=move |kind| {
                                    view! {
                                        <button
                                            class:active=move || config.get().kind == kind
                                            on:click=move |_| {
                                                config.update(|c| c.kind = kind);
                                            }
                                        >
                                            {kind.label()}
                                        </button>
                                    }
                                }
                            />
                        </div>
                    </div>

                    <div class="control-group">
                        <label>"Message"</label>
                        <input
                            type="text"
                            prop:value=move || config.get().message
                            on:input=move |ev| {
                                let value = event_target_value(&ev);
                                config.update(|c| c.message = value);
                            }
                        />
                    </div>

                    <div class="control-group">
                        <label>"Description"</label>
                        <input
                            type="text"
                            placeholder="Optional description..."
                            prop:value=move || config.get().description
                            on:input=move |ev| {
                                let value = event_target_value(&ev);
                                config.update(|c| c.description = value);
                            }
                        />
                    </div>

                    <div class="control-group">
                        <label>"Duration"</label>
                        <div class="duration-selector">
                            <button
                                class:active=move || config.get().duration.is_none()
                                on:click=move |_| {
                                    config.update(|c| c.duration = None);
                                }
                            >
                                "Default"
                            </button>

                            <For
                                each=|| vec![500, 1000, 3000, 5000, 10000]
                                key=|duration| *duration
                                children=move |duration| {
                                    view! {
                                        <button
                                            class:active=move || config.get().duration == Some(duration)
                                            on:click=move |_| {
                                                config.update(|c| c.duration = Some(duration));
                                            }
                                        >
                                            {format!("{:.1}s", duration as f64 / 1000.0)}
                                        </button>
                                    }
                                }
                            />
                        </div>
                    </div>

                    <button class="preview-button" on:click=move |_| fire_demo(config.get())>
                        "Show toast"
                    </button>
                </section>

                <section class="playground-panel code-panel">
                    <div class="panel-heading">
                        <div>
                            <h2>"Generated code"</h2>
                            <p>"Your configuration as Rust code."</p>
                        </div>
                        <span class="code-language">"RUST"</span>
                    </div>

                    <pre class="code-preview">
                        <code>{move || generate_code(&config.get())}</code>
                    </pre>

                    <div class="code-footer">
                        "Automatically updated when you change an option."
                    </div>
                </section>
            </div>

            <footer class="playground-footer">
                "Built with " <a href="https://leptos.dev" target="_blank">
                    "Leptos"
                </a> " and " <a href="https://github.com" target="_blank">
                    "Rust"
                </a>
            </footer>
        </div>
    }
}

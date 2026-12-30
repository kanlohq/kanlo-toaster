use kanlo_toaster::{Toast, Toaster};
use leptos::prelude::*;
use wasm_bindgen_test::*;
use web_sys::{js_sys, wasm_bindgen::{self, JsCast}};

wasm_bindgen_test_configure!(run_in_browser);

#[component]
fn TestApp() -> impl IntoView {
    let toast = Toast::new();

    provide_context(toast.clone());

    let success = toast.clone();
    let error = toast.clone();
    let warning = toast.clone();
    let info = toast;

    view! {
        <main>
            <Toaster />

            <button
                id="success-button"
                on:click=move |_| success.success("Success message")
            >
                "Success"
            </button>

            <button
                id="error-button"
                on:click=move |_| error.error("Error message")
            >
                "Error"
            </button>

            <button
                id="warning-button"
                on:click=move |_| warning.warning("Warning message")
            >
                "Warning"
            </button>

            <button
                id="info-button"
                on:click=move |_| info.info("Info message")
            >
                "Info"
            </button>
        </main>
    }
}

fn document() -> web_sys::Document {
    web_sys::window().unwrap().document().unwrap()
}

fn mount_test_app() -> (
    web_sys::HtmlElement,
    impl Sized,
) {
    let container = document()
        .create_element("div")
        .unwrap()
        .dyn_into::<web_sys::HtmlElement>()
        .unwrap();

    document()
        .body()
        .unwrap()
        .append_child(&container)
        .unwrap();

    let handle = mount_to(
        container.clone(),
        || view! { <TestApp /> },
    );

    (container, handle)
}

fn click_button(container: &web_sys::Element, id: &str) {
    let button = container
        .query_selector(&format!("#{id}"))
        .unwrap()
        .expect("Button should exist");

    let event = web_sys::MouseEvent::new("click").unwrap();

    button.dispatch_event(&event).unwrap();
}

fn assert_toast(container: &web_sys::Element, class: &str, message: &str) {
    let toast = container
        .query_selector(class)
        .unwrap()
        .expect("Toast should exist");

    assert_eq!(toast.text_content().unwrap(), message);
}

#[wasm_bindgen_test]
fn toaster_renders() {
    let (container, _handle) = mount_test_app();

    web_sys::console::log_1(&container.inner_html().into());

    assert!(
        container.query_selector("#kanlo-toaster").unwrap().is_some()
    );
}

#[wasm_bindgen_test]
async fn success_toast_renders() {
    let (container, _handle) = mount_test_app();

    click_button(&container, "success-button");
    
    let promise = js_sys::Promise::resolve(&wasm_bindgen::JsValue::NULL);
    wasm_bindgen_futures::JsFuture::from(promise)
        .await
        .unwrap();

    assert_toast(
        &container,
        ".kanlo-toast--success",
        "Success message",
    );
}

#[wasm_bindgen_test]
async fn error_toast_renders() {
    let (container, _handle) = mount_test_app();

    click_button(&container, "error-button");
    
    let promise = js_sys::Promise::resolve(&wasm_bindgen::JsValue::NULL);
    wasm_bindgen_futures::JsFuture::from(promise)
        .await
        .unwrap();

    assert_toast(
        &container,
        ".kanlo-toast--error",
        "Error message",
    );
}

#[wasm_bindgen_test]
async fn warning_toast_renders() {
    let (container, _handle) = mount_test_app();

    click_button(&container, "warning-button");
    
    let promise = js_sys::Promise::resolve(&wasm_bindgen::JsValue::NULL);
    wasm_bindgen_futures::JsFuture::from(promise)
        .await
        .unwrap();

    assert_toast(
        &container,
        ".kanlo-toast--warning",
        "Warning message",
    );
}

#[wasm_bindgen_test]
async fn info_toast_renders() {
    let (container, _handle) = mount_test_app();

    click_button(&container, "info-button");

    let promise = js_sys::Promise::resolve(&wasm_bindgen::JsValue::NULL);
    wasm_bindgen_futures::JsFuture::from(promise)
        .await
        .unwrap();

    assert_toast(
        &container,
        ".kanlo-toast--info",
        "Info message",
    );
}
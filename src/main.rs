use dioxus::prelude::*;

fn main() {
    dioxus::launch(app);
}

#[component]
fn app() -> Element {
    rsx! {
        div {
            style: "display: flex; flex-direction: column; align-items: center; padding: 20px; gap: 12px;",

            h2 { "Robot Controller" }

            // Top row: Forward
            button {
                style: "width: 120px; height: 70px; font-size: 20px;",
                onclick: move |_| send_command('F'),
                "▲ Forward"
            }

            // Middle row: Left | Stop | Right
            div {
                style: "display: flex; gap: 12px;",
                button {
                    style: "width: 80px; height: 70px; font-size: 18px;",
                    onclick: move |_| send_command('L'),
                    "◀ Left"
                }
                button {
                    style: "width: 80px; height: 70px; font-size: 18px; background-color: #cc3333;",
                    onclick: move |_| send_command('S'),
                    "■ Stop"
                }
                button {
                    style: "width: 80px; height: 70px; font-size: 18px;",
                    onclick: move |_| send_command('R'),
                    "Right ▶"
                }
            }

            // Bottom row: Backward
            button {
                style: "width: 120px; height: 70px; font-size: 20px;",
                onclick: move |_| send_command('B'),
                "▼ Backward"
            }
        }
    }
}

/// Phase 1 stub — replace with Bluetooth/Wi-Fi send logic in Phase 2.
fn send_command(cmd: char) {
    // For now, just log. Later this will call the transport layer.
    log::info!("Command requested: {}", cmd);
}

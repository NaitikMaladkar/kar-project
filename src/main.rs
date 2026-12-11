use dioxus::prelude::*;

fn main() {
    dioxus::launch(app);
}

#[component]
fn app() -> Element {
    rsx! {
        style { dangerous_inner_html: STYLES }

        div { class: "app",
            header { class: "header",
                h1 { "Robot Controller" }
                div { class: "status-pill disconnected",
                    span { class: "dot" }
                    span { "Disconnected" }
                }
            }

            main { class: "dpad",
                button { class: "btn up",    onclick: move |_| send_command('F'), "▲" }
                button { class: "btn left",  onclick: move |_| send_command('L'), "◀" }
                button { class: "btn stop",  onclick: move |_| send_command('S'), "■" }
                button { class: "btn right", onclick: move |_| send_command('R'), "▶" }
                button { class: "btn down",  onclick: move |_| send_command('B'), "▼" }
            }

            footer { class: "footer",
                span { "ESP32 · Dual Transport" }
            }
        }
    }
}

const STYLES: &str = r#"
    * { box-sizing: border-box; margin: 0; padding: 0; }

    body {
        font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
        background: #0d1117;
        color: #e6edf3;
        -webkit-tap-highlight-color: transparent;
        user-select: none;
        overflow: hidden;
    }

    .app {
        min-height: 100vh;
        display: flex;
        flex-direction: column;
        background: radial-gradient(circle at 50% 0%, #161b22 0%, #0d1117 65%);
    }

    .header {
        padding: 28px 20px 16px;
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: 14px;
    }

    .header h1 {
        font-size: 19px;
        font-weight: 600;
        letter-spacing: 0.4px;
    }

    .status-pill {
        display: inline-flex;
        align-items: center;
        gap: 8px;
        padding: 6px 14px;
        border-radius: 999px;
        font-size: 12px;
        font-weight: 500;
        background: rgba(255, 255, 255, 0.04);
        border: 1px solid rgba(255, 255, 255, 0.08);
    }

    .status-pill .dot {
        width: 8px;
        height: 8px;
        border-radius: 50%;
        background: #f85149;
        transition: background 0.3s ease, box-shadow 0.3s ease;
    }

    .status-pill.disconnected { color: #8b949e; }
    .status-pill.connected    { color: #3fb950; }
    .status-pill.connected .dot {
        background: #3fb950;
        box-shadow: 0 0 10px #3fb950;
    }

    .dpad {
        flex: 1;
        display: grid;
        grid-template-columns: repeat(3, 1fr);
        grid-template-rows: repeat(3, 1fr);
        gap: 14px;
        padding: 20px;
        width: 100%;
        max-width: 440px;
        margin: 0 auto;
    }

    .btn {
        border: none;
        border-radius: 22px;
        background: #21262d;
        color: #e6edf3;
        font-size: 36px;
        font-weight: 600;
        cursor: pointer;
        transition: transform 0.1s ease, background 0.15s ease, box-shadow 0.15s ease;
        box-shadow: 0 2px 6px rgba(0, 0, 0, 0.35),
                    inset 0 1px 0 rgba(255, 255, 255, 0.06);
        display: flex;
        align-items: center;
        justify-content: center;
        min-height: 84px;
        -webkit-tap-highlight-color: transparent;
    }

    .btn:hover { background: #2a3038; }

    .btn:active {
        transform: scale(0.94);
        background: #30363d;
        box-shadow: 0 1px 3px rgba(0, 0, 0, 0.4),
                    inset 0 2px 4px rgba(0, 0, 0, 0.3);
    }

    .up    { grid-column: 2; grid-row: 1; }
    .left  { grid-column: 1; grid-row: 2; }
    .stop  { grid-column: 2; grid-row: 2; background: #a82527; color: #fff; font-size: 28px; }
    .stop:hover  { background: #bc2a2c; }
    .stop:active { background: #d12a2b; }
    .right { grid-column: 3; grid-row: 2; }
    .down  { grid-column: 2; grid-row: 3; }

    .footer {
        padding: 18px;
        text-align: center;
        font-size: 10px;
        color: #484f58;
        letter-spacing: 1.5px;
        text-transform: uppercase;
    }
"#;

fn send_command(cmd: char) {
    log::info!("Command requested: {}", cmd);
}

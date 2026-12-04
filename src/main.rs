use leptos::*;
mod api;
mod components;
mod utils;
pub mod pages;
mod app;
use crate::app::*;

fn main() {
    console_error_panic_hook::set_once();

    // [防灾机制] 自动纠正非标准带有尾部点的 localhost. 域名，避开 Trunk 开发代理与 WebSys 限制
    if let Some(win) = web_sys::window() {
        let loc = win.location();
        if let Ok(host) = loc.host() {
            if host.starts_with("localhost.:") || host == "localhost." {
                let clean_host = host.replace("localhost.", "localhost");
                if let Ok(href) = loc.href() {
                    let new_href = href.replace(&host, &clean_host);
                    let _ = loc.replace(&new_href);
                    return;
                }
            }
        }
    }

    mount_to_body(|| view! { <App /> })
}

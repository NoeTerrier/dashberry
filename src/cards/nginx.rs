use std::str::FromStr;

use colorhash::ColorHash;
use dioxus::prelude::*;
use dioxus_icons::lucide::{AppWindow, Hash, House, Logs, Signpost};
use reqwest::Method;

use crate::{
    backend::nginx_status,
    cards::common::{InfoType, Row},
    components::{
        card::{Card, CardAction, CardContent, CardHeader, CardTitle},
        input::Input,
        scroll_area::ScrollArea,
    },
};

#[component]
pub fn NginxPathCard() -> Element {
    let mut nginx_logs = use_signal(|| None);

    use_future(move || async move {
        nginx_logs.set(Some(nginx_status().await.unwrap()));
    });

    rsx!(
        Card {
            CardHeader {
                CardTitle { Signpost {} "Paths" }
            }
            CardContent {
                match &*nginx_logs.read_unchecked() {
                    Some(logs) => {
                        rsx! {
                            ScrollArea {
                                height: "20em",
                                for log in &logs.http_paths {
                                    Row { label: &log.0, value: &log.1, info_type: InfoType::Accent }
                                }
                            }
                        }
                    },
                    None => rsx! { p { "Loading..." } }
                }
            }
        }
    )
}

#[component]
pub fn NginxCodeCard() -> Element {
    let mut nginx_logs = use_signal(|| None);

    use_future(move || async move {
        nginx_logs.set(Some(nginx_status().await.unwrap()));
    });

    rsx!(
        Card {
            CardHeader {
                CardTitle { Hash {} "Status Code" }
            }
            CardContent {
                match &*nginx_logs.read_unchecked() {
                    Some(logs) => {
                        rsx! {
                            ScrollArea {
                                height: "20em",
                                for log in &logs.status_codes {
                                    div {
                                        class: "row",
                                        CodePill { code: log.0 }
                                        span { "{log.1}" }
                                    }
                                }
                            }
                        }
                    },
                    None => rsx! { p { "Loading..." } }
                }
            }
        }
    )
}

fn code_to_class(code: u16) -> String {
    match code {
        100..200 => "information",
        200..300 => "success",
        300..400 => "redirect",
        400..500 => "client_error",
        500..600 => "server_error",
        _ => "black",
    }
    .to_string()
}

fn method_to_class(method: &Method) -> String {
    match *method {
        Method::GET => "get",
        Method::POST | Method::PUT => "post",
        Method::PATCH => "modify",
        Method::DELETE => "delete",
        _ => "",
    }
    .to_string()
}

#[component]
pub fn CodePill(code: u16) -> Element {
    let code_class = code_to_class(code);
    let title = if let Ok(code) = StatusCode::from_u16(code) {
        code.canonical_reason().unwrap_or_default()
    } else {
        ""
    };
    rsx! {
        div {
            class: format!("pill {code_class}"),
            title: title,
            {code.to_string()}
        }
    }
}

#[component]
pub fn MethodPill(method: Method) -> Element {
    let method_class = method_to_class(&method);
    rsx! {
        div {
            class: format!("pill {method_class}"),
            {method.to_string()}
        }
    }
}

#[component]
pub fn NginxUserAgentsCard() -> Element {
    let mut nginx_logs = use_signal(|| None);

    use_future(move || async move {
        nginx_logs.set(Some(nginx_status().await.unwrap()));
    });

    rsx!(
        Card {
            big: true,
            CardHeader {
                CardTitle { AppWindow {} "User Agents" }
            }
            CardContent {
                match &*nginx_logs.read_unchecked() {
                    Some(logs) => {
                        rsx! {
                            ScrollArea {
                                height: "20em",
                                for log in &logs.user_agents {
                                    Row { label: &log.0, value: &log.1, info_type: InfoType::Accent }
                                }
                            }
                        }
                    },
                    None => rsx! { p { "Loading..." } }
                }
            }
        }
    )
}

#[component]
pub fn NginxHostsCard() -> Element {
    let mut nginx_logs = use_signal(|| None);

    use_future(move || async move {
        nginx_logs.set(Some(nginx_status().await.unwrap()));
    });

    rsx!(
        Card {
            CardHeader {
                CardTitle { House {} "Hosts" }
            }
            CardContent {
                match &*nginx_logs.read_unchecked() {
                    Some(logs) => {
                        rsx! {
                            div {
                                for log in &logs.hosts {
                                    Row { label: &log.0, value: &log.1, info_type: InfoType::Accent }
                                }
                            }
                        }
                    },
                    None => rsx! { p { "Loading..." } }
                }
            }
        }
    )
}

#[component]
pub fn NginxLogsCard() -> Element {
    let mut nginx_logs = use_signal(|| None);

    let mut search_field = use_signal(String::new);

    let color_hash = ColorHash::new().lightness(50.0);

    use_future(move || async move {
        nginx_logs.set(Some(nginx_status().await.unwrap()));
    });

    rsx!(
        Card {
            big: true,
            tall: true,
            CardHeader {
                CardTitle { Logs {} "Logs" }
                CardAction {
                    Input {
                        oninput: move |e: FormEvent| search_field.set(e.value()),
                        placeholder: "Search",
                        value: search_field,
                        div {"test"}
                    }
                }
            }
            CardContent {
                match &*nginx_logs.read_unchecked() {
                    Some(logs) => {
                        rsx! {
                            ScrollArea {
                                height: "50em",
                                for log in logs.logs.iter().filter(|log| log.to_string().contains(&*search_field.read())) {
                                    {
                                        let client_color = color_hash.hex(&log.client_ip);
                                        let timestamp = log.timestamp.replace("T", " ").replace("+00:00", "");
                                        rsx! {
                                            div {
                                                class: "nginx-log-line",
                                                span { "[{timestamp}]" }
                                                CodePill { code: log.status_code }
                                                span { style:"color:{client_color};", "{log.client_ip}" }
                                                MethodPill { method: Method::from_str(&log.http_method).unwrap() }
                                                span { "{log.host} {log.http_path}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                    None => rsx! { p { "Loading..." } }
                }
            }
        }
    )
}

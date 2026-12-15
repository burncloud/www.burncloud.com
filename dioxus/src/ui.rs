use super::{Lang, CONSOLE, CONTACT};
use dioxus::prelude::*;

pub fn glyph(name: &str) -> Element {
    let path = match name {
        "book" => "M12 6C9 3 4 4 2 5v14c3-1 7-1 10 1 3-2 7-2 10-1V5c-2-1-7-2-10 1v14",
        "terminal" => "M4 6l6 6-6 6m8 0h8",
        "globe" => {
            "M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0zM2 12h20M12 2C6 7 6 17 12 22c6-5 6-15 0-20z"
        }
        "copy" => "M9 8h11v13H9zM15 4V3H4v13h1",
        "chip" => "M5 5h14v14H5zM9 9h6v6H9zm0-4V2m6 3V2M9 19v3m6-3v3M5 9H2m3 6H2m17-6h3m-3 6h3",
        "mail" => "M2 5h20v14H2zM2 6l10 8L22 6",
        "menu" => "M3 7h18M3 16h18",
        "search" => "M18 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0zM16 16l5 5",
        "lock" => "M5 10h14v11H5zM8 10V7a4 4 0 0 1 8 0v3m-4 4v3",
        "stack" => "M2 7l10-5 10 5-10 5zM2 12l10 5 10-5M2 17l10 5 10-5",
        _ => "M4 12h4l3-8 3 16 3-8h4",
    };
    rsx! {svg {class:"ico",xmlns:"http://www.w3.org/2000/svg", view_box:"0 0 24 24", width:"20",height:"20",fill:"none",stroke:"currentColor",stroke_width:"1.7",stroke_linecap:"round",stroke_linejoin:"round","aria-hidden":"true",path{d:path}}}
}
fn logo(l: Lang) -> Element {
    rsx! {a { class:"logo", href:l.path(""), img {src:"/assets/mark.svg",alt:"",width:"38",height:"26"} "BurnCloud"}}
}
pub fn header(l: Lang, route: &str) -> Element {
    let alt = Lang(!l.0).path(if route == "404" { "" } else { route });
    let links = [
        ("models", l.t("Models", "模型目录")),
        ("gpu", l.t("GPU Cloud", "GPU 云算力")),
        ("docs", l.t("Developers", "开发文档")),
        ("models/#pricing", l.t("Pricing", "价格估算")),
        ("contact", l.t("Contact", "联系我们")),
    ];
    rsx! {header {class:"top", div {class:"wrap bar",
        {logo(l)}
        if route!="pay" {
            nav {id:"nav","aria-label":l.t("Main","主导航"),for (slug,name) in links {
                a {class:if route==slug{"current"}else{""}, href:if slug.contains('#'){format!("{}#pricing",l.path("models"))}else{l.path(slug)},"{name}"}
            }}
        }
        div {class:"actions",
            a {class:"locale", href:alt, lang:Lang(!l.0).code(), "aria-label":l.t("简体中文","English"),{glyph("globe")} {l.t("中文","EN")}}
            if route!="pay" {
                a {class:"btn navbtn", href:CONSOLE,{glyph("terminal")}{l.t("Console","控制台")}}
                button {id:"menu","aria-controls":"nav","aria-expanded":"false","aria-label":l.t("Menu","菜单"),{glyph("menu")}}
            }
        }
    }}}
}
pub fn footer(l: Lang) -> Element {
    rsx! {footer{div {class:"wrap",
        div{class:"foot-links",
            div{ {logo(l)} p{"广州奔云人工智能科技有限公司"} a {class:"mono",href:"mailto:{CONTACT}","{CONTACT}"} }
            div{h3 { {l.t("Platform","平台")} } a{href:l.path("models"),{l.t("Model directory","模型目录")}} a{href:l.path("gpu"),{l.t("GPU cloud","GPU 云算力")}} a{href:format!("{}#pricing",l.path("models")),{l.t("Cost calculator","费用计算器")}}}
            div{h3{{l.t("Developers","开发者")}} a{href:l.path("docs"),{l.t("Quickstart","快速接入")}} a{href:format!("{}#errors",l.path("docs")),{l.t("API errors","错误代码")}} a{href:CONSOLE,{l.t("Console","控制台")}}}
            div{h3{{l.t("Support","支持")}} a{href:l.path("contact"),{l.t("Contact sales","联系销售")}} a{href:format!("{}#faq",l.path("")),{l.t("FAQ","常见问题")}} a{href:l.path("pay"),{l.t("Order payment","订单支付")}}}
        }
        div{class:"bottom",span{"© 2026 BurnCloud"}a{href:"https://www.burncloud.com/privacy.html",{l.t("Privacy","隐私政策")}}a{href:"https://www.burncloud.com/terms.html",{l.t("Terms","服务条款")}}}
    }}}
}
pub fn kicker(text: &str) -> Element {
    rsx! {div {class:"kicker",i{"aria-hidden":"true"} "{text}"}}
}
pub fn intro(tag: &str, title: &str, desc: &str) -> Element {
    rsx! {div {class:"intro",{kicker(tag)} h1{"{title}"} p{"{desc}"}}}
}
pub fn get_in_touch(l: Lang) -> Element {
    rsx! {section {class:"cta", div {class:"wrap ctarow",
      div {h2{{l.t("Bring your workload.","聊聊你的 AI 负载。")}} p{{l.t("Tell us which models you run and how much capacity you need.","告诉我们模型、预期吞吐量与容量需求。")}}}
      a {class:"btn primary", href:l.path("contact"),{glyph("mail")}{l.t("Contact sales","联系销售")}}
    }}}
}

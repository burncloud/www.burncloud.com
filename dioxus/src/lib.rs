//! 从本地素材生成中英文产品站。
#![forbid(unsafe_code)]
mod interactive;
mod pages;
mod ui;
use dioxus::prelude::*;
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::{fs, io, path::Path};

const BASE: &str = "https://www.burncloud.com";
const CONTACT: &str = "contact@burncloud.com";
const PRICING: &str = "https://ai.burncloud.com/pricing";
const CONSOLE: &str = "https://ai.burncloud.com/login";
const ROUTES: [&str; 6] = ["", "models", "gpu", "docs", "contact", "pay"];
#[derive(Clone, Copy)]
struct Lang(bool);
impl Lang {
    fn t<'a>(self, en: &'a str, zh: &'a str) -> &'a str {
        if self.0 {
            zh
        } else {
            en
        }
    }
    fn path(self, slug: &str) -> String {
        let prefix = self.t("/", "/zh-cn/");
        if slug.is_empty() {
            prefix.to_owned()
        } else {
            format!("{prefix}{slug}/")
        }
    }
    fn code(self) -> &'static str {
        self.t("en", "zh-CN")
    }
    fn meta(self, route: &str) -> (&'static str, &'static str) {
        match route{
            ""=>(self.t("BurnCloud | AI Model API & GPU Cloud","BurnCloud 奔云 | AI 模型 API 与 GPU 云算力"),self.t("Use one API to route requests across AI models, track token costs and plan dedicated GPU capacity for training or inference with BurnCloud.","BurnCloud 奔云提供统一的 AI 模型 API、Token 用量核算与 GPU 云算力。比较模型、估算推理成本，查看接入示例并咨询专用 GPU 集群。")),
            "models"=>(self.t("AI Model Directory & Token Cost Calculator | BurnCloud","AI 模型目录与 Token 费用计算器 | BurnCloud 奔云"),self.t("Explore OpenAI, Claude, Gemini, DeepSeek and Grok model families. Estimate costs using input, cached input and output token rates.","比较 OpenAI、Claude、Gemini、DeepSeek 与 Grok 模型系列，按普通输入、缓存输入和输出 Token 费率估算调用成本。")),
            "gpu"=>(self.t("GPU Cloud for AI Training & Inference | BurnCloud","GPU 云算力租赁与集群规划 | BurnCloud 奔云"),self.t("Plan a dedicated GPU deployment for model training, fine-tuning or private inference. Estimate GPU hours and request a capacity review.","为大模型训练、微调和私有推理规划独享 GPU 算力，估算 GPU 卡时并提交集群需求。")),
            "docs"=>(self.t("Chat Completions API Quickstart | BurnCloud Docs","对话 API 快速接入指南 | BurnCloud 开发文档"),self.t("Make your first chat request with cURL, Python or JavaScript. Learn how to authenticate, read a stream and handle gateway status codes.","使用 cURL、Python 或 JavaScript 调用对话接口。了解 API Key 鉴权、流式返回、用量核对与常见错误处理。")),
            "contact"=>(self.t("Contact BurnCloud | AI API & GPU Enquiries","联系奔云 | AI 接口与 GPU 需求咨询"),self.t("Discuss your AI model API, GPU infrastructure or billing requirements with the BurnCloud team by email.","联系 BurnCloud 奔云团队，咨询模型接口、GPU 集群选型、商务合作或订单核对。")),
            "pay"=>(self.t("Secure Order Checkout | BurnCloud","订单支付与核对 | BurnCloud 奔云"),self.t("Review your BurnCloud order and continue to Airwallex for secure checkout.","核对 BurnCloud 订单，前往 Airwallex 托管收银台支付并查询付款状态。")),
            _=>("Page not found | BurnCloud","The requested resource could not be found."),
        }
    }
}

fn metadata(l: Lang, route: &str) -> Value {
    let (name, description) = l.meta(route);
    let url = format!("{BASE}{}", l.path(route));
    let org = format!("{BASE}/#organization");
    let web = format!("{BASE}/#website");
    let mut graph = vec![
        json!({"@type":"Organization","@id":org,"name":"BurnCloud","alternateName":"奔云","legalName":"广州奔云人工智能科技有限公司","url":format!("{BASE}/"),"email":CONTACT,"logo":format!("{BASE}/assets/mark.svg")}),
        json!({"@type":"WebSite","@id":web,"name":"BurnCloud","url":format!("{BASE}/"),"inLanguage":["en","zh-CN"],"publisher":{"@id":org}}),
        json!({"@type":match route{"contact"=>"ContactPage","models"=>"CollectionPage",_=>"WebPage"},"@id":format!("{url}#page"),"url":url,"name":name,"description":description,"inLanguage":l.code(),"isPartOf":{"@id":web}}),
    ];
    if route.is_empty() || route == "gpu" {
        let service = if route.is_empty() {
            l.t("AI model API", "AI 模型 API")
        } else {
            l.t("GPU cloud", "GPU 云算力")
        };
        graph.push(json!({"@type":"Service","name":format!("BurnCloud {service}"),"serviceType":service,"provider":{"@id":org},"url":url,"description":description}));
    }
    if route.is_empty() {
        let faq=pages::faq_data(l).map(|(q,a)|json!({"@type":"Question","name":q,"acceptedAnswer":{"@type":"Answer","text":a}}));
        graph.push(json!({"@type":"FAQPage","@id":format!("{url}#faq"),"inLanguage":l.code(),"mainEntity":faq}));
    } else if route == "models" {
        let entries=pages::BRANDS.iter().enumerate().map(|(i,(n,slug,_))|json!({"@type":"ListItem","position":i+1,"name":n,"url":format!("{url}#{slug}")})).collect::<Vec<_>>();
        graph.push(json!({"@type":"ItemList","itemListElement":entries}));
    } else if route == "docs" {
        graph.push(json!({"@type":"TechArticle","headline":name,"description":description,"inLanguage":l.code(),"author":{"@id":org},"mainEntityOfPage":url}));
    }
    json!({"@context":"https://schema.org","@graph":graph})
}
fn document(l: Lang, route: &str) -> Element {
    let (title, description) = l.meta(route);
    let target = format!("{BASE}{}", l.path(route));
    let schema = metadata(l, route).to_string().replace('<', "\\u003c");

    let robots = if matches!(route, "pay" | "404") {
        "noindex,nofollow,noarchive"
    } else {
        "index,follow,max-image-preview:large"
    };
    let js = if route == "pay" {
        "/assets/pay.js"
    } else {
        "/assets/site.js"
    };
    let alt_en = format!("{BASE}{}", Lang(false).path(route));
    let alt_zh = format!("{BASE}{}", Lang(true).path(route));
    rsx! {

            head {
                meta { charset:"utf-8" }
                meta { name:"viewport", content:"width=device-width,initial-scale=1" }
                meta { name:"theme-color", content:"#090909" }
                meta { name:"referrer", content:"no-referrer" }
                title { "{title}" }
                meta { name:"description", content:description }
                meta { name:"robots", content:robots }
                if route!="404" {
                link { rel:"canonical", href:"{target}" }
                link { rel:"alternate", hreflang:"en",href:"{alt_en}" }
                link { rel:"alternate", hreflang:"zh-CN",href:"{alt_zh}" }
                link { rel:"alternate", hreflang:"x-default",href:"{alt_en}" }
                }
                link { rel:"icon",href:"/assets/mark.svg",r#type:"image/svg+xml" }
                meta { property:"og:site_name",content:"BurnCloud" }
                if route!="404" {meta { property:"og:url",content:"{target}" }}
                meta { property:"og:type",content:"website" }
                meta { property:"og:title",content:title }
                meta { property:"og:description",content:description }
                meta { property:"og:image",content:"{BASE}/assets/core.webp" }
                meta { name:"twitter:card",content:"summary_large_image" }
                link { rel:"preload",href:"/assets/geist.woff2",r#as:"font",r#type:"font/woff2",crossorigin:"anonymous" }
                if route.is_empty(){link { rel:"preload",href:"/assets/core.webp",r#as:"image" }}
                link {rel:"stylesheet",href:"/assets/style.css"}
                if route!="404" {script { r#type:"application/ld+json", dangerous_inner_html:schema }}
                script {src:js,defer:true}
            }
            body {
                a {class:"skip",href:"#main",{l.t("Skip to content","跳至正文")}}
                {ui::header(l,route)}
                main { id:"main",
                    {match route {
                        ""=>pages::home(l),
                        "models"=>pages::models(l),
                        "gpu"=>pages::gpu(l),
                        "docs"=>interactive::docs(l),
                        "contact"=>interactive::contact(l),
                        "pay"=>interactive::pay(l),
                        _=>rsx!{div { class:"wrap sub short", h1{"404"} p{"Page not found."} a{class:"btn primary",href:"/","BurnCloud"}}},
                    }}
                }
                {ui::footer(l)}
            }
    }
}
/// 从根目录下的 `assets` 读取素材，将页面写入同级的 `dist`。
///
/// 每次发布应使用单独的构建目录，函数会覆盖同名文件，保留其他文件。
///
/// # Errors
///
/// 目录创建、素材读取或文件写入失败时返回相应的错误。
///
/// ```
/// use std::{env, fs, io};
/// let root = env::temp_dir().join(format!("burncloud-example-{}", std::process::id()));
/// fs::create_dir(&root)?;
/// fs::create_dir(root.join("assets"))?;
/// burncloud_www::write_site(&root)?;
/// assert!(root.join("dist/index.html").is_file());
/// assert!(root.join("dist/zh-cn/index.html").is_file());
/// fs::remove_dir_all(root)?;
/// # Ok::<(), io::Error>(())
/// ```
pub fn write_site(root: &Path) -> io::Result<()> {
    let dist = root.join("dist");
    let assets = dist.join("assets");
    fs::create_dir_all(&assets)?;
    for file in fs::read_dir(root.join("assets"))? {
        let file = file?;
        if file.file_type()?.is_file() {
            fs::copy(file.path(), assets.join(file.file_name()))?;
        }
    }
    let mut sitemap=String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    let mut guide=String::from("# BurnCloud · 奔云\n\n> A unified AI model API and dedicated GPU cloud. Contact: contact@burncloud.com\n");
    for l in [Lang(false), Lang(true)] {
        writeln!(guide, "\n## {}\n", l.code()).map_err(io::Error::other)?;
        for route in ROUTES {
            let path = l.path(route);
            let dir = dist.join(path.trim_start_matches('/'));
            fs::create_dir_all(&dir)?;
            let html = dioxus_ssr::render_element(document(l, route));
            fs::write(
                dir.join("index.html"),
                format!("<!doctype html>\n<html lang=\"{}\">{html}</html>", l.code()),
            )?;
            if route != "pay" {
                let (title, desc) = l.meta(route);
                writeln!(sitemap, "  <url><loc>{BASE}{path}</loc></url>")
                    .map_err(io::Error::other)?;
                writeln!(guide, "- [{title}]({BASE}{path}) — {desc}").map_err(io::Error::other)?;
            }
        }
    }
    sitemap.push_str("</urlset>\n");
    fs::write(
        dist.join("404.html"),
        format!(
            "<!doctype html>\n<html lang=\"en\">{}</html>",
            dioxus_ssr::render_element(document(Lang(false), "404"))
        ),
    )?;
    fs::write(dist.join("sitemap.xml"), sitemap)?;
    fs::write(dist.join("llms.txt"), guide)?;
    fs::write(
        dist.join("robots.txt"),
        format!("User-agent: *\nAllow: /\nDisallow: /api/pay/\nSitemap: {BASE}/sitemap.xml\n"),
    )?;
    Ok(())
}

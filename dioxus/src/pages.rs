use super::{
    interactive,
    ui::{get_in_touch, glyph, intro, kicker},
    Lang, PRICING,
};
use dioxus::prelude::*;
pub const BRANDS: [(&str, &str, u16); 5] = [
    ("OpenAI", "openai", 86),
    ("Claude", "claude", 97),
    ("Gemini", "gemini", 98),
    ("DeepSeek", "deepseek", 131),
    ("Grok", "grok", 63),
];
pub fn faq_data(l: Lang) -> [(&'static str, &'static str); 5] {
    [
        (l.t("What is BurnCloud?","BurnCloud 是什么？"),l.t("BurnCloud is an AI infrastructure platform. It provides a unified model API for hosted inference and dedicated GPU capacity for teams running their own workloads.","BurnCloud 奔云是一个 AI 基础设施平台。开发团队可以通过统一 API 调用托管模型，也可以租用独享 GPU 运行自己的任务。")),
        (l.t("Can I use an existing OpenAI client?","原有的 OpenAI 客户端可以直接接入吗？"),l.t("For compatible chat models, set the API base URL, API key and model ID from your BurnCloud console. Verify tools, streaming and optional parameters for each model before switching traffic.","可以。接入兼容的对话模型时，使用 BurnCloud 控制台提供的接口地址、API Key 和模型 ID。切换流量前，请逐个模型核对工具调用、流式输出和可选参数。")),
        (l.t("How are tokens billed?","Token 如何计费？"),l.t("Multiply each billable token count by its rate per million and divide by one million. When cached input is billed separately, subtract it from total input first. Your account price and usage records determine the final charge.","各类计费用量乘以对应的每百万 Token 费率，再除以一百万。缓存输入单独计费时，要先从总输入中扣除缓存命中量。最终金额以账户价格和用量记录为准。")),
        (l.t("When should I choose dedicated GPUs?","什么时候需要独享 GPU？"),l.t("Use the model API when you want hosted inference. Consider dedicated GPUs when you need to control model weights, runtime versions, training jobs or cluster topology.","使用托管推理时，可直接接入模型 API。需要控制模型权重、运行环境、训练任务或集群拓扑时，可评估独享 GPU。")),
        (l.t("How do I pay an existing order?","已有订单如何付款？"),l.t("Open the checkout link issued for your order and verify the amount and currency. Card details are entered on Airwallex’s hosted checkout. Return to the order page to check the verified payment status.","通过订单专属链接打开收银台，确认金额与币种。银行卡信息在 Airwallex 托管页面填写。返回订单页查看服务端核验后的付款状态。")),
    ]
}
fn emblem(n: &str, id: &str, w: u16) -> Element {
    rsx! {span {class:"emblem",
        img {src:"/assets/{id}.svg",alt:"",width:"32",height:"32"}
        img {src:"/assets/{id}-text.svg",alt:n,width:"{w}",height:"24"}
    }}
}
pub fn home(l: Lang) -> Element {
    let models = l.path("models");
    rsx! {
        section {class:"hero",
          div {class:"wrap hero-grid",
            div{class:"hero-copy",
                {kicker(l.t("AI infrastructure","AI 基础设施"))}
                h1 { {l.t("One API.","一个接口，")} br{} {l.t("Many models","多种模型")} span {class:"dot","."} }
                p{{l.t("Route requests across AI models, track token costs, and run private workloads on dedicated GPUs.","用一个 API 调用多种模型，按 Token 核算成本。也可使用独享 GPU 部署私有模型。")}}
                div{class:"buttons",
                    a{class:"btn primary",href:"{models}",{glyph("stack")}{l.t("Explore models","浏览模型")}}
                    a{class:"btn secondary",href:l.path("docs"),{glyph("book")}{l.t("Read docs","开发文档")}}
                }
            }
            div {class:"machine",
                div{class:"traces","aria-hidden":"true"}
                img {class:"core",src:"/assets/core.webp",width:"1280",height:"1280","fetchpriority":"high",alt:l.t("An exploded view of a BurnCloud accelerator with three compute layers","奔云加速器的三层算力结构示意图")}
                for pos in ["lt","rt","lb","rb"] {i{class:"cross {pos}","aria-hidden":"true"}}
            }
          }
        }
        section {class:"partners","aria-label":l.t("Model families","模型系列"),div{class:"wrap strip",
            for (n,id,w) in BRANDS {
                a { href:"{models}#{id}", {emblem(n,id,w)} }
            }
        }}
        section {class:"wrap split feature",
            div { {kicker(l.t("Model gateway","模型网关"))}
                h2{{l.t("Switch models,","切换模型，") }br{}{l.t("keep your code.","保留现有代码。")}}
                p{{l.t("Use a single chat endpoint for compatible models. Change the model ID in your request, then compare cost and output on the same task.","兼容模型共用同一个对话接口。修改请求中的模型 ID，即可在同一任务上比较用量、成本与回答。")}}
                a {class:"btn secondary", href:l.path("docs"), {glyph("terminal")} {l.t("Quickstart","快速接入")}}
            }
            {interactive::code(l)}
        }
        section {class:"band",div {class:"wrap split feature gpu-feature",
            {gpu_art()}
            div { {kicker(l.t("Dedicated compute","独享算力"))}
                h2{{l.t("Your weights.","你的模型权重，")}br{}{l.t("Your GPU cluster.","你的 GPU 集群。")}}
                p{{l.t("Choose GPU capacity for fine-tuning, batch processing or private inference. Plan the workload in GPU hours before requesting a quote.","为微调、批量处理或私有推理选择算力。先估算所需 GPU 卡时，再与团队确认可用容量与报价。")}}
                a {class:"btn secondary",href:l.path("gpu"),{glyph("chip")}{l.t("Plan GPU capacity","规划 GPU 容量")}}
            }
        }}
        section {class:"wrap faq",id:"faq",div{ {kicker(l.t("FAQ","解答"))} h2{{l.t("Common questions","常见问题")}}}
            div{for (q,a) in faq_data(l) {details{summary{"{q}"}p{"{a}"}}}}
        }
        {get_in_touch(l)}
    }
}
fn gpu_art() -> Element {
    rsx! {div { class:"gpu-art","aria-hidden":"true",
        div{class:"racks",for _ in 0..3 {div{class:"rack",for _ in 0..7{div{class:"server",i{} i{}b{}b{}b{}}}}}}
    }}
}
pub fn models(l: Lang) -> Element {
    let briefs = [
        (
            l.t("GPT family", "GPT 系列"),
            l.t(
                "Writing, code and structured responses",
                "文本写作、代码与结构化输出",
            ),
        ),
        (
            l.t("Claude family", "Claude 系列"),
            l.t("Document analysis and code review", "文档分析与代码审查"),
        ),
        (
            l.t("Gemini family", "Gemini 系列"),
            l.t("Text and multimodal workflows", "文本与多模态处理"),
        ),
        (
            l.t("DeepSeek family", "DeepSeek 系列"),
            l.t("Reasoning, coding and chat", "推理、编程与对话"),
        ),
        (
            l.t("Grok family", "Grok 系列"),
            l.t("Conversation and text analysis", "对话与文本分析"),
        ),
    ];
    rsx! {div {class:"wrap sub",
        {intro(l.t("Model API","模型 API"),l.t("Model directory","模型目录"),l.t("Find a model family by task. Check your console for the exact model IDs, supported features and current account rates.","按任务查找模型系列。可用的模型 ID、功能与实际费率请以账户控制台为准。"))}
        div{class:"catalog-tools",label{class:"search",{glyph("search")}input {id:"search",r#type:"search","aria-label":l.t("Filter models","筛选模型"),placeholder:l.t("Search models or tasks","搜索模型或任务")}}
        a{class:"btn secondary",href:PRICING,{l.t("Account pricing","查看账户价格")}}}
        div{class:"catalog", for ((n,id,w),(family,note)) in BRANDS.into_iter().zip(briefs) {
            article {id:id,class:"provider", "data-vendor":n, {emblem(n,id,w)} div{h2{"{family}"}p{"{note}"}}a{class:"textlink",href:format!("{}?family={id}",l.path("docs")),{l.t("API guide","接入说明")}}}
        }
        p {id:"empty",role:"status",hidden:true,{l.t("No matching models. Try another name or task.","没有匹配的模型。请尝试其他名称或任务。")}}}
        {interactive::calculator(l)}
    }{get_in_touch(l)}}
}
pub fn gpu(l: Lang) -> Element {
    rsx! {
        div {class:"wrap sub",
            div{ class:"split gpu-head", {intro(l.t("GPU cloud","GPU 云算力"),l.t("Dedicated GPUs","独享 GPU 算力"),l.t("Build a training cluster, fine-tune a model or keep inference inside your own runtime. Ask our team about H200, H100 and A100 availability.","为集群训练、模型微调和私有推理配置独享算力。请联系团队确认 H200、H100 和 A100 等机型的可用容量。"))} {gpu_art()} }
            div{class:"trio",for (t,d) in [
                (l.t("Training","训练"),l.t("Specify model size, precision, parallelism and interconnect requirements.","提供参数量、精度、并行策略与互联要求。")),
                (l.t("Fine-tuning","微调"),l.t("Include context length, batch size and whether you will use adapters.","提供上下文长度、批次大小与微调方式。")),
                (l.t("Inference","推理"),l.t("Share expected concurrency, tokens per second and latency targets.","提供预期并发、每秒 Token 数与延迟目标。"))
            ]{article{h2{"{t}"}p{"{d}"}}}}
            section {class:"tool split",id:"capacity",
                div{{kicker(l.t("Workload planner","用量规划"))}h2{{l.t("GPU hours","GPU 卡时")}}p{{l.t("GPU hours equal the number of GPUs multiplied by runtime in hours. Availability, pricing and network options require a quote.","GPU 卡时等于 GPU 数量乘以运行小时数。实际库存、价格与网络配置按报价确认。")}}}
                form {id:"gpu-form",class:"panel inputs",action:l.path("contact"),method:"get",
                    input {r#type:"hidden",name:"topic",value:"gpu"}
                    label{{l.t("GPU type","GPU 型号")}select {name:"gpu",for g in ["H200","H100","A100"]{option {value:g,"{g}"}}}}
                    label{{l.t("GPU count","GPU 数量")}input {name:"count",r#type:"number",required:true,min:"1",max:"100000",step:"1",value:"8"}}
                    label{{l.t("Hours per GPU","每张卡运行小时数")}input {name:"hours",r#type:"number",required:true,min:"1",max:"87600",step:"1",value:"24"}}
                    div{class:"result",span{{l.t("Total GPU hours","总卡时")}} output {id:"gpu-result","192"}}
                    button {class:"btn primary",r#type:"submit",{l.t("Request a quote","咨询报价")}}
                }
            }
        }
    }
}

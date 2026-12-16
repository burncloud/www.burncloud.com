use super::{
    ui::{glyph, intro, kicker},
    Lang, CONSOLE, CONTACT,
};
use dioxus::prelude::*;

const SNIPPETS: [(&str, &str); 3] = [
    (
        "cURL",
        r#"curl "$BURNCLOUD_BASE_URL/chat/completions" \
  -H "Authorization: Bearer $BURNCLOUD_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "model": "'"$BURNCLOUD_MODEL"'",
    "messages": [
      {"role": "user", "content": "Hello!"}
    ],
    "stream": false
  }'"#,
    ),
    (
        "Python",
        r#"import os
from openai import OpenAI

client = OpenAI(
    base_url=os.environ["BURNCLOUD_BASE_URL"],
    api_key=os.environ["BURNCLOUD_API_KEY"],
)
reply = client.chat.completions.create(
    model=os.environ["BURNCLOUD_MODEL"],
    messages=[{"role":"user", "content":"Hello!"}],
)
print(reply.choices[0].message.content)"#,
    ),
    (
        "Node.js",
        r#"import OpenAI from "openai";

const client = new OpenAI({
  baseURL: process.env.BURNCLOUD_BASE_URL,
  apiKey: process.env.BURNCLOUD_API_KEY,
});
const reply = await client.chat.completions.create({
  model: process.env.BURNCLOUD_MODEL,
  messages: [{role: "user", content: "Hello!"}],
});
console.log(reply.choices[0].message.content);"#,
    ),
];
pub fn code(l: Lang) -> Element {
    rsx! {div {class:"code panel",
        div {class:"tabs",for (i,(lang,_)) in SNIPPETS.iter().enumerate() {
            button {r#type:"button","data-example":"{i}","aria-pressed":if i==0{"true"}else{"false"},"{lang}"}
        }
        button {r#type:"button",class:"copy","aria-label":l.t("Copy code","复制代码"),{glyph("copy")}span{role:"status",{l.t("Copy","复制")}}}}
        for (i,(_,text)) in SNIPPETS.iter().enumerate(){pre {hidden:i!=0,tabindex:"0",code{"{text}"}}}
    }}
}
pub fn docs(l: Lang) -> Element {
    rsx! {div{class:"wrap sub",
        {intro(l.t("Developers","开发者"),l.t("Your first API call","第一个 API 请求"),l.t("Send a chat request from your server using an OpenAI-compatible client or plain HTTP.","通过兼容 OpenAI 的客户端或 HTTP 在服务端发起对话请求。"))}
        div {class:"split doc",
           div{
             div{class:"endpoint",strong{"POST"} code{"/v1/chat/completions"}}
             p {id:"chosen",hidden:true}
             h2{{l.t("Configure your client","配置客户端")}}
             p{{l.t("Copy the base URL including /v1, an active model ID, and a newly created key from your console. Set them as server environment variables.","从控制台复制包含 /v1 的基础地址、已启用的模型 ID 和新建的密钥。在服务端设置下列环境变量。")}}
             ul{li{code{"BURNCLOUD_BASE_URL"}}li{code{"BURNCLOUD_MODEL"}}li{code{"BURNCLOUD_API_KEY"}}}
             p{{l.t("Keep keys out of browser code. For Python or Node.js, install the openai package first.","请勿将密钥写入浏览器代码。使用 Python 或 Node.js 时，先安装 openai 包。")}}
             a {class:"btn secondary",href:CONSOLE,{glyph("terminal")}{l.t("Open console","进入控制台")}}
           }
           {code(l)}
        }
        section {class:"split guide",
           div {h2{{l.t("Streaming & usage","流式返回与用量")}} p{{l.t("Set stream to true for server-sent events. Read each data frame until [DONE]. If supported, request stream_options.include_usage to receive final usage. A missing usage record does not imply zero cost.","设置 stream 为 true 接收 SSE 事件，逐帧读取至 [DONE]。若模型支持，开启 stream_options.include_usage 获取最终用量。用量缺失不代表费用为零。")}}}
           div {h2{{l.t("Verify a response","核对调用结果")}} p{{l.t("For a regular response, read choices[0].message.content and the usage object. Record the request ID returned by the service and compare it with your usage history before retrying an interrupted call.","普通响应可查看 choices[0].message.content 与 usage。保存服务端返回的请求号。若调用中断，请先核对用量记录，再决定是否重试。")}}}
        }
        section {class:"errors",id:"errors",h2{{l.t("API status codes","API 状态码")}}
         for (code,msg) in [
            ("401",l.t("Verify the API key and its permissions.","检查密钥是否有效并具有调用权限。")),
            ("402",l.t("Review the account balance and spending limits.","检查余额与消费限额。")),
            ("404",l.t("Check the endpoint and the model ID available to your account.","检查接口路径与账户可用模型 ID。")),
            ("409",l.t("Check the original request before resubmitting a duplicate.","请求重复。请先核对原始请求。")),
            ("429",l.t("Reduce the request rate and retry with backoff.","降低请求频率，延迟重试。")),
            ("5xx",l.t("Keep the request ID and check the previous result before retrying.","保留请求号，重试前先检查当前处理结果。"))
         ] {p{code{"{code}"}"{msg}"}}
        }
    }}
}
pub fn calculator(l: Lang) -> Element {
    rsx! {section {class:"tool split",id:"pricing",
        div{{kicker(l.t("Pricing","价格"))}
            h2{{l.t("Estimate token costs","估算 Token 费用")}}
            p{{l.t("Use the rates from your account. Count cache hits as part of the input total. If all input has the same rate, leave cached tokens at zero.","请按账户费率填写。总输入包含缓存命中量。输入单价统一时，缓存数量填零。")}}
            p{class:"notice",{l.t("Illustrative rates in USD per million tokens. This estimate is not a quote.","初始值为示例费率，单位是美元 / 百万 Token。估算结果不构成报价。")}}
        }
        form {class:"panel inputs",id:"cost-form",
            div{class:"numbers", for (name,caption,initial) in [
                ("input",l.t("Total input","总输入 Token"),"1000000"),("inputRate",l.t("Input rate","输入费率"),"2.5"),
                ("cached",l.t("Cached input","缓存 Token"),"200000"),("cachedRate",l.t("Cache rate","缓存费率"),"1.25"),
                ("output",l.t("Output tokens","输出 Token"),"100000"),("outputRate",l.t("Output rate","输出费率"),"10")
            ]{
                label{ "{caption}" input{r#type:"number",name:name,required:true,min:"0",max:if name.ends_with("Rate"){"1000000"}else{"1000000000000"},step:if name.ends_with("Rate"){"0.000001"}else{"1"},value:initial}}
            }}
            div{class:"result",span{{l.t("Estimated cost","预估费用")}}output {id:"cost-result","$3.250000"}}
            p{id:"cost-error",hidden:true,role:"alert"}
            button {r#type:"reset",class:"btn secondary",{l.t("Reset example","恢复示例")}}
        }
    }}
}
pub fn contact(l: Lang) -> Element {
    rsx! {div{class:"wrap sub split reach",
        div{{intro(l.t("Contact","联系团队"),l.t("Talk to BurnCloud","联系奔云"),l.t("Tell us about your project or include an order reference for a billing question. Never include passwords, keys or card details.","介绍你的项目，或提供需要核对的订单号。请勿填写密码、密钥或银行卡信息。"))}
        a{href:"mailto:{CONTACT}",class:"mail",{glyph("mail")}"{CONTACT}"} }
        form {class:"panel inputs",id:"contact-form",method:"dialog",
            label{{l.t("Topic","咨询类型")} select {name:"topic",
                option{value:"api",{l.t("Model API","模型接口")}}
                option{value:"gpu",{l.t("GPU cloud","GPU 算力")}}
                option{value:"billing",{l.t("Order & billing","订单与对账")}}
            }}
            label{{l.t("Work email","工作邮箱")}input{name:"email",r#type:"email",autocomplete:"email",placeholder:"you@company.com",maxlength:"200",required:true}}
            label{{l.t("Message","需求说明")}textarea{name:"message",rows:"5",maxlength:"700",required:true,placeholder:l.t("Model, region, scale and timing…","模型、地区、规模和计划时间…")}}
            p{class:"fine",{l.t("Prepare a draft locally, then send it with your email app.","在本机生成邮件草稿，确认后通过邮件应用发送。")}}
            button{class:"btn primary",r#type:"submit",{glyph("mail")}{l.t("Prepare email","生成邮件草稿")}}
            div{id:"draft",hidden:true,role:"status",
                p{{l.t("Draft ready. Send it from your email app or copy the text.","草稿已生成。请从邮件应用发送，或复制正文。")}}
                a{class:"textlink",id:"mailto",href:"mailto:{CONTACT}",{l.t("Open email app","打开邮件应用")}}
                button{id:"copy-message",class:"textlink",r#type:"button",{l.t("Copy draft","复制草稿")}}
            }
        }
    }}
}
pub fn pay(l: Lang) -> Element {
    rsx! {div{class:"wrap sub short checkout",
        div{class:"panel inputs", {kicker(l.t("Billing","账务"))}h1{{l.t("Order payment","订单支付")}}
            div{id:"pay-detail",hidden:true,
              for (id,k) in [("order",l.t("Order","订单号")),("amount",l.t("Amount","金额")),("env",l.t("Channel","支付渠道")),("state",l.t("Status","状态"))]{
                  div {class:"pair",span{"{k}"}strong{id:"pay-{id}"}}
              }
            }
            p{id:"pay-message",role:"status",{l.t("Open your personal order link to confirm the amount and continue to checkout.","请通过订单专属链接进入，核对金额并继续付款。")}}
            button {id:"pay-button",class:"btn primary",hidden:true,{l.t("Pay with Airwallex","前往 Airwallex 支付")}}
            button {id:"pay-refresh",class:"btn secondary",hidden:true,{l.t("Refresh status","刷新状态")}}
            a{class:"textlink",href:format!("{}?topic=billing",l.path("contact")),{l.t("Contact billing support","联系账务支持")}}
        }
        p{class:"fine",{glyph("lock")}{l.t("Card details are entered only on Airwallex.","银行卡信息仅在 Airwallex 托管页面填写。")}}
    }}
}

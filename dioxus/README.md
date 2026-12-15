# BurnCloud · Dioxus 产品站

本目录保存独立候选版本。现有根目录静态站和 Astro 项目继续使用原来的发布方式。请在本目录内构建。

本项目用 Rust 和 Dioxus SSR 直接生成 HTML。页面无需加载 WASM 即可阅读。模型目录筛选、卡时与费用计算、代码示例和邮件草稿由同源脚本增强。界面中显示的价格为可修改的示例。页面不声明模型库存或报价。

## 构建和验证

在本目录执行以下命令。交付包内包含离线依赖。独立源码首次构建时通过 Cargo 获取锁定依赖。

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings -D clippy::pedantic
cargo test --workspace --all-targets --all-features --locked
cargo test --locked --workspace --doc
cargo run --locked
python3 tests/audit_site.py dist
node --check assets/site.js
node --check assets/pay.js
node --test tests/payment-ui.test.mjs
```

本地浏览器回归可在临时静态站点根目录把 `tests/responsive.html.in` 复制为 `responsive.html`。仅在 localhost 或 127.0.0.1 运行。它在同源框架内检查 5 种宽度和中英文交互。该文件不随站点发布。正式支付服务禁用内嵌。

## 站点部署

若单独启用候选版本，静态站点的根目录只能使用生成的 `dist/`。本次没有启用发布。上线前用空的暂存目录生成构建，校验通过后整体切换并保留旧版本。根路径为英文，中文路径为 `/zh-cn/`。各目录需支持 index.html。未知路径使用 404.html，并保留 HTTP 404。线上域名为 www.burncloud.com，预览域名不替代正式 canonical。

保留旧站的 privacy.html、terms.html、博客、多语言页面及其静态依赖。两份政策文件继续由原站提供。切换前检查其适用主体、数据流和收单说明。核对历史 URL 的跳转，合并原站 Sitemap 与 robots 规则，避免使原内容失去入口。控制台登录与账户价格跳转到 ai.burncloud.com。联系表单仅在本地生成可复制的邮件草稿。

`/pay/` 与 `/zh-cn/pay/` 均禁止索引。公开页面不包含付款令牌。真实使用时在同一 HTTPS 来源将 `/api/pay/` 转发给 burncloud-pay，保持原始请求体、Origin、签名头、Set-Cookie 与 Cookie。两个付款页和所有支付接口禁用缓存、第三方统计、框架嵌入和敏感日志。禁止给静态目录添加密钥或数据库。本目录只含前端，支付服务需单独部署。仅部署静态站不会生成订单或扣款。

## 素材

品牌芯片为概念插图，不代表自研芯片或实物照片。字体和图标的许可文本在 assets 目录。第三方标识只用来说明模型系列。

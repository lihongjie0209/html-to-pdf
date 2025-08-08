use anyhow::anyhow;
use headless_chrome::protocol::cdp::Page;
use headless_chrome::{Browser, LaunchOptions};
use std::error::Error;

use clap::Parser;
use env_logger::{Builder, Env};
use headless_chrome::browser::default_executable;
use headless_chrome::types::{PrintToPdfOptions, TransferMode};
use log::{LevelFilter, debug, error, info, log};

#[derive(Parser, Debug)]
#[command(name = "htmltopdf")]
#[command(about = "html 转 pdf 工具")]
#[command(version = "1.0")]
struct Cli {
    /// 必需的位置参数
    #[arg(help = "输入 HTML 文件路径 或 URL")]
    input: String,

    /// 可选的短选项和长选项
    #[arg(short, long, help = "输出文件路径， 默认为输入文件路径加上 .pdf 后缀")]
    output: Option<String>,

    /// 布尔标志
    #[arg(long, help = "显示浏览器窗口")]
    #[arg(default_value_t = false)]
    no_headless: bool,

    /// pdf 生成时的其他选项

    #[arg(long)]
    landscape: Option<bool>,
    #[arg(long)]
    display_header_footer: Option<bool>,
    #[arg(long)]
    print_background: Option<bool>,
    #[arg(long)]
    scale: Option<f64>,
    #[arg(long)]
    paper_width: Option<f64>,
    #[arg(long)]
    paper_height: Option<f64>,
    #[arg(long)]
    margin_top: Option<f64>,
    #[arg(long)]
    margin_bottom: Option<f64>,
    #[arg(long)]
    margin_left: Option<f64>,
    #[arg(long)]
    margin_right: Option<f64>,
    #[arg(long)]
    page_ranges: Option<String>,
    #[arg(long)]
    ignore_invalid_page_ranges: Option<bool>,
    #[arg(long)]
    header_template: Option<String>,
    #[arg(long)]
    footer_template: Option<String>,
    #[arg(long)]
    prefer_css_page_size: Option<bool>,
    #[arg(long)]
    generate_document_outline: Option<bool>,
    #[arg(long)]
    generate_tagged_pdf: Option<bool>,
}

fn main() -> anyhow::Result<()> {
    init_logger();

    let mut args = Cli::parse();

    info!("解析命令行参数: {args:#?}");

    process_args(&mut args);

    let launch_options = LaunchOptions::default_builder()
        .path(Some(default_executable().map_err(|e| anyhow!(e))?))
        .headless(!args.no_headless)
        .build()?;

    let browser = Browser::new(launch_options.clone())?;

    debug!("浏览器启动成功:{launch_options:#?} ");

    let tab = browser.new_tab()?;

    debug!("新建标签页成功");

    if args.input.starts_with("http://") || args.input.starts_with("https://") {
        // 如果是 URL，直接导航到该 URL
        tab.navigate_to(&args.input)?;
    } else {
        // 如果是本地文件，使用 file:// 协议
        let file_url = format!("file://{}", args.input);
        tab.navigate_to(&file_url)?;
    }

    debug!("导航到页面成功: {}", args.input);

    // 等待页面加载完成
    tab.wait_until_navigated()?;

    debug!("页面加载完成");

    // 获取页面内容

    let default_options = PrintToPdfOptions::default();
    let result = tab.print_to_pdf(Some(PrintToPdfOptions {
        landscape: args.landscape.or(default_options.landscape),
        display_header_footer:  args.display_header_footer.or(default_options.display_header_footer),
        print_background: args.print_background.or(default_options.print_background),
        scale: args.scale.or(default_options.scale),
        paper_width: args.paper_width.or(default_options.paper_width),
        paper_height: args.paper_height.or(default_options.paper_height),
        margin_top: args.margin_top.or(default_options.margin_top),
        margin_bottom: args.margin_bottom.or(default_options.margin_bottom),
        margin_left: args.margin_left.or(default_options.margin_left),
        margin_right: args.margin_right.or(default_options.margin_right),

        page_ranges: args.page_ranges.or(default_options.page_ranges),
        ignore_invalid_page_ranges: args.ignore_invalid_page_ranges.or(default_options.ignore_invalid_page_ranges),
        header_template: args.header_template.or(default_options.header_template),
        footer_template: args.footer_template.or(default_options.footer_template),
        prefer_css_page_size: args.prefer_css_page_size.or(default_options.prefer_css_page_size),

        transfer_mode: default_options.transfer_mode, // 使用流传输模式
        generate_document_outline: args.generate_document_outline.or(default_options.generate_document_outline),
        generate_tagged_pdf: args.generate_tagged_pdf.or(default_options.generate_tagged_pdf),

    }));

    match result {
        Ok(pdf_data) => {
            // 将 PDF 数据写入文件
            std::fs::write(args.output.as_ref().unwrap(), pdf_data)?;
            info!("PDF 文件已成功生成: {}", args.output.as_ref().unwrap());
        }
        Err(e) => {
            error!("生成 PDF 时出错: {}", e);
            return Err(e);
        }
    }

    info!("程序执行完毕");

    return Ok(());
}

fn process_args(mut args: &mut Cli) {
    if let None = &args.output {
        // 如果没有提供输出文件路径，则使用输入文件路径加上 .pdf 后缀 需要考虑url的情形， 只取最后的文件名部分+pdf

        if args.input.starts_with("http://") || args.input.starts_with("https://") {
            let url_parts: Vec<&str> = args.input.split('/').collect();
            let file_name = url_parts.last().unwrap_or(&"default.pdf");
            args.output = Some(format!("{}.pdf", file_name));
        } else {
            args.output = Some(format!("{}.pdf", args.input));
        }
    }
}

fn init_logger() {
    let env = Env::default().default_filter_or("info");
    env_logger::init_from_env(env);
}

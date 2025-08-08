# htmltopdf

一个将HTML文件或URL转换为PDF的命令行工具。

## 功能特点

- 支持从本地HTML文件生成PDF
- 支持从网页URL生成PDF
- 提供多种PDF输出选项（页面大小、方向、边距等）
- 跨平台支持：Windows、macOS和Linux

## 安装

从[GitHub Releases](https://github.com/YOURUSERNAME/html-to-pdf/releases)下载适合您平台的预编译二进制文件。

## 使用方法

```bash
# 基本用法
htmltopdf input.html

# 指定输出文件
htmltopdf input.html --output output.pdf

# 从URL生成PDF
htmltopdf https://example.com --output example.pdf

# 横向打印
htmltopdf input.html --landscape true

# 显示浏览器窗口（调试用）
htmltopdf input.html --no-headless
```

## 参数选项

```
输入 HTML 文件路径 或 URL
  必需的位置参数

选项:
  -o, --output <OUTPUT>  输出文件路径，默认为输入文件路径加上.pdf后缀
      --no-headless      显示浏览器窗口
      --landscape <LANDSCAPE>
      --display-header-footer <DISPLAY_HEADER_FOOTER>
      --print-background <PRINT_BACKGROUND>
      --scale <SCALE>
      --paper-width <PAPER_WIDTH>
      --paper-height <PAPER_HEIGHT>
      --margin-top <MARGIN_TOP>
      --margin-bottom <MARGIN_BOTTOM>
      --margin-left <MARGIN_LEFT>
      --margin-right <MARGIN_RIGHT>
  -h, --help             显示帮助信息
  -V, --version          显示版本信息
```

## 从源码构建

需要安装Rust工具链：

```bash
# 克隆仓库
git clone https://github.com/YOURUSERNAME/html-to-pdf.git
cd html-to-pdf

# 构建
cargo build --release

# 可执行文件位于
# target/release/htmltopdf
```

## 跨平台构建

请参考`.cargo/config.toml`中的配置进行跨平台构建。

## 许可证

MIT

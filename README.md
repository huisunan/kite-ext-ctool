# Ctool Plus

在 Kite 中输入 `ctool` 按回车。离线开发工具箱：编解码、时间、数据、文本和网络计算，在本地处理。

搭配支持 `kite_plugin_command` 的 Kite，可以直接在启动器搜索全部 79 个工具。试试 `时间戳`、`sjc`、`Base64解码`、`regex` 或 `文本对比`，选中结果按回车即可打开。输入 `Base64 解码 S2l0ZQ==` 会同时带入参数。单个工具也能固定到 Kite 首页，与工具箱内的星标分开保存。旧版宿主仍可使用 `ctool` 主入口。

## 开发与安装

在左栏按名称或分类搜索，回车打开第一项。窄窗口从标题旁的菜单打开工具列表。支持 `ctool 1700000000`、`ctool https://example.org`、`ctool b64 Kite`。点击标题旁的星标加入收藏；仅收藏列表保存在 Kite 的 `ctool/favorites.json`。

时间戳互转支持秒、毫秒和本地日期时间，可直接填入「现在」或「今天零点」，按行复制或复制全部。其他工具可点击「示例」试用，补充所需参数后点击对应操作，或按 `⌘ Enter`（Windows 为 `Ctrl + Enter`）。点击「回填」可用结果替换输入。

工具目录及测试样例见 [src/tools.rs](src/tools.rs)。按操作方向分别列出 79 个入口，包含时间、编解码、结构化数据、文本、摘要与生成、网络和单位换算。JWT 查看只解码；AES-256-GCM 使用 32 字节随机密钥（十六进制），输出为 Base64 编码的 12 字节随机 nonce、密文和认证标签。单次输入上限 256 KiB，结果上限 1 MiB。

将本仓库和 [huisunan/kite](https://github.com/huisunan/kite) 放在同级目录，保持 Rust 工具链与宿主一致。
在本仓库执行 `cargo test --locked`、`cargo build --release --locked`。
Windows x64 可将 `target/release/kite_ext_ctool.dll` 拖入 Kite。
macOS 先构建两个架构，再将 `dist/kite-ext-ctool-macos-universal.zip` 拖入 Kite：

```sh
cargo build --locked --release --target aarch64-apple-darwin --target x86_64-apple-darwin
bash tools/package-macos.sh
```

可在 Kite 仓库用隔离数据目录预览：

```sh
KITE_DATA_DIR="$PWD/target/preview-data" KITE_PLUGIN_DIR="$PWD/../kite-ext-ctool/target/release" cargo run --locked --bin kite-preview -- target/ctool.bmp --ext-keyword ctool --frames 5
```

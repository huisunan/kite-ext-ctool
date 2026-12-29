use super::{ALL, Entry, Tool, Toolbox};
use Tool::*;
use cpui::{IconName as Icon, Key as KeyboardKey, Shortcut, Ui};
use kite_sdk::PluginCtx;

#[cfg(target_os = "macos")]
const RUN_KEY: &str = "⌘ Enter";
#[cfg(not(target_os = "macos"))]
const RUN_KEY: &str = "Ctrl + Enter";

impl Entry {
    fn icon(&self) -> Icon {
        match self.category {
            "时间" => Icon::Clock,
            "编解码" => Icon::Code,
            "结构化数据" => Icon::Braces,
            "文本" => Icon::Text,
            "安全与生成" => Icon::Lock,
            "网络与开发" => Icon::Globe,
            _ => Icon::ArrowLeftRight,
        }
    }

    fn matches(&self, needle: &str) -> bool {
        needle.is_empty()
            || format!("{} {} {:?}", self.category, self.name, self.tool)
                .to_lowercase()
                .contains(needle)
    }

    fn single_line(&self) -> bool {
        self.tool.generator()
            || matches!(self.category, "时间" | "单位换算" | "网络与开发")
            || matches!(self.tool, Names | Jwt)
    }

    fn label(&self) -> &'static str {
        match self.tool {
            DiffDates => "结束日期",
            Schedule => "Cron 表达式",
            Compare => "原文",
            Match | Replace => "待匹配文本",
            Uuid4 | Uuid7 => "生成数量 · 1–1024",
            Password | Random => "字符数 · 1–1024",
            Encrypt => "明文",
            Decrypt => "密文 · Base64",
            Pretty | Compact | Pointer | ToCsv | ToQuery | ToYaml => "JSON 输入",
            Un64 | Gunzip | B64Hex => "Base64 输入",
            ParseUrl => "网址",
            Calc => "算式",
            _ if self.category == "单位换算" => "输入数值",
            _ => "输入",
        }
    }

    fn action(&self) -> &'static str {
        match self.tool {
            Match => "匹配",
            Replace => "替换",
            Compare => "对比",
            Schedule => "预览",
            Pretty => "格式化",
            Compact | Gzip => "压缩",
            Gunzip => "解压",
            Encrypt => "加密",
            Decrypt => "解密",
            B64 | B64url | EscapeUrl | Uni => "编码",
            Un64 | Un64url | UnescapeUrl | UnUni => "解码",
            DiffDates | Calc | Hmac256 | Sha1 | Sha256Sum | Sha512Sum => "计算",
            ParseUrl | Jwt => "解析",
            _ if self.tool.generator() => "生成",
            _ if self.category == "文本" => "执行",
            _ => "转换",
        }
    }
}

fn icon_button(ui: &mut Ui<'_>, icon: Icon, label: &str) -> bool {
    ui.button(label)
        .icon(icon)
        .icon_only()
        .tooltip(label)
        .small()
        .ghost()
        .clicked()
}

fn copy(ui: &mut Ui<'_>, ctx: &PluginCtx<'_>, label: &str, value: &str) {
    if icon_button(ui, Icon::Copy, &format!("复制{label}")) {
        ctx.copy_text(value);
    }
}

impl Toolbox {
    pub(super) fn render(&mut self, ui: &mut Ui<'_>, ctx: &PluginCtx<'_>) {
        let width = ui.available_width();
        let mobile = width < 510.;
        let sidebar = if width < 645. { 156 } else { 186 };
        let compact = if mobile { width < 440. } else { width < 670. };
        ui.row()
            .fill()
            .gap(if compact { 10 } else { 16 })
            .children(|ui| {
                if !mobile || self.show_menu {
                    ui.column()
                        .h_fill()
                        .gap(8)
                        .when(!mobile, |c| c.w(sidebar))
                        .when(mobile, |c| c.w_fill())
                        .children(|ui| self.navigation(ui, mobile));
                    if mobile {
                        return;
                    }
                    ui.vertical_separator();
                }
                ui.key(self.active.name, |ui| {
                    ui.column().fill().gap(12).children(|ui| {
                        self.header(ui, ctx, mobile, compact);
                        ui.separator();
                        let execute = ui.shortcut_pressed(Shortcut::command(KeyboardKey::Enter));
                        if matches!(self.active.tool, Time | Now) {
                            ui.scroll().fill().children(|ui| {
                                ui.column()
                                    .w_fill()
                                    .gap(16)
                                    .children(|ui| self.clock(ui, ctx, compact, execute));
                            });
                        } else {
                            self.editor(ui, ctx, compact, execute);
                        }
                        ui.row().w_fill().gap(5).items_center().children(|ui| {
                            let muted = ui.theme().muted_foreground;
                            ui.icon(Icon::ShieldCheck).size(14).text_color(muted);
                            ui.text("本地处理 · 仅保存收藏").muted().text_sm();
                            ui.spacer();
                            if !compact && self.active.tool != Ascii {
                                ui.text(format!(
                                    "{RUN_KEY}  {}",
                                    if self.active.tool == Now {
                                        "刷新"
                                    } else {
                                        self.active.action()
                                    }
                                ))
                                .muted()
                                .text_sm();
                            }
                        });
                    });
                });
            });
    }

    fn navigation(&mut self, ui: &mut Ui<'_>, mobile: bool) {
        if mobile
            && ui
                .button("返回工具")
                .icon(Icon::ArrowLeft)
                .ghost()
                .small()
                .clicked()
        {
            self.show_menu = false;
        }
        let search = ui
            .text_input(&mut self.search)
            .icon(Icon::Search)
            .clearable()
            .placeholder("搜索工具或分类")
            .aria_label("搜索工具或分类")
            .w_fill()
            .response();
        let needle = self.search.trim().to_lowercase();
        ui.segmented(&mut self.starred)
            .small()
            .w_fill()
            .aria_label("工具范围")
            .children(|s| {
                s.item(false, format!("全部 {}", ALL.len()));
                s.item(true, format!("收藏 {}", self.favorites.len()))
                    .icon(Icon::Star);
            });
        let mut selected = None;
        let mut current = self.active.tool;
        let mut theme = ui.theme();
        theme.row_height = theme.control_height_sm.max(27.);
        let mut active_theme = theme;
        active_theme.foreground = theme.accent.mix(theme.foreground, 0.3);
        active_theme.muted = theme
            .surface
            .mix(theme.accent, if theme.is_dark() { 0.24 } else { 0.12 });
        ui.key((&needle, self.starred), |ui| {
            ui.scroll().fill().children(|ui| {
                ui.column().w_fill().pr(4).gap(1).children(|ui| {
                    let mut first = true;
                    for group in ALL.chunk_by(|a, b| a.category == b.category) {
                        let mut heading = true;
                        for item in group {
                            let favorite = self.favorites.contains(item.name);
                            if self.starred && !favorite || !item.matches(&needle) {
                                continue;
                            }
                            if heading {
                                ui.row()
                                    .w_fill()
                                    .px(8)
                                    .pt(6)
                                    .pb(3)
                                    .gap(6)
                                    .items_center()
                                    .children(|ui| {
                                        ui.icon(item.icon())
                                            .size(14)
                                            .text_color(theme.muted_foreground);
                                        ui.text(item.category).text_sm().font_semibold().muted();
                                    });
                                heading = false;
                            }
                            let active = self.active.tool == item.tool;
                            let response =
                                ui.with_theme(if active { active_theme } else { theme }, |ui| {
                                    ui.sidebar_item(&mut current, item.tool, item.name)
                                        .when(favorite, |row| row.badge("★"))
                                        .when(active && !favorite, |row| row.badge("●"))
                                        .response()
                                });
                            if active && self.focus && needle.is_empty() {
                                ui.scroll_into_view(&response);
                            }
                            if response.clicked()
                                || response.changed()
                                || first && search.submitted()
                            {
                                selected = Some(item);
                            }
                            first = false;
                        }
                    }
                    if first {
                        ui.column()
                            .w_fill()
                            .pt(24)
                            .gap(6)
                            .items_center()
                            .children(|ui| {
                                if self.starred && self.favorites.is_empty() {
                                    ui.text("暂无收藏").font_medium();
                                    ui.text("在工具标题旁点击收藏").muted().text_sm();
                                } else {
                                    ui.text("未找到工具").muted();
                                    if ui.button("重置筛选").small().ghost().clicked() {
                                        self.search.clear();
                                        self.starred = false;
                                    }
                                }
                            });
                    }
                });
            });
        });
        if let Some(item) = selected {
            if item.tool == self.active.tool {
                self.show_menu = false;
                self.focus = true;
                return;
            }
            let keep = if item.tool.generator()
                || self.active.tool.secret()
                || self.active.tool.generator()
            {
                String::new()
            } else {
                std::mem::take(&mut self.input)
            };
            self.select(item, &keep);
        }
    }

    fn header(&mut self, ui: &mut Ui<'_>, ctx: &PluginCtx<'_>, mobile: bool, compact: bool) {
        let entry = self.active;
        let favorite = self.favorites.contains(entry.name);
        let t = ui.theme();
        ui.row().w_fill().items_center().gap(10).children(|ui| {
            if mobile {
                if icon_button(ui, Icon::Menu, "打开工具列表") {
                    self.show_menu = true;
                }
            } else {
                ui.row()
                    .size(34, 34)
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .bg(t.surface.mix(t.accent, 0.12))
                    .children(|ui| {
                        ui.icon(entry.icon()).size(19).text_color(t.accent);
                    });
            }
            ui.heading(entry.name).w_fill().truncate();
            let label = if favorite {
                "取消收藏"
            } else {
                "加入收藏"
            };
            if ui
                .button(if favorite { "已收藏" } else { "收藏" })
                .small()
                .icon(Icon::Star)
                .when(!favorite, |b| b.ghost())
                .when(compact && !favorite, |b| b.icon_only())
                .tooltip(label)
                .clicked()
                && self.favorite().is_err()
            {
                ctx.notify("无法保存收藏");
            }
        });
    }

    fn clock(&mut self, ui: &mut Ui<'_>, ctx: &PluginCtx<'_>, compact: bool, execute: bool) {
        let t = ui.theme();
        if self.active.tool == Time {
            ui.column().w_fill().gap(7).children(|ui| {
                ui.row().w_fill().items_center().children(|ui| {
                    ui.text("时间戳或本地日期时间").font_semibold().w_fill();
                    if let Some(time) = &self.time {
                        ui.text(time.source).text_sm().muted();
                    }
                });
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    let field = ui
                        .text_input(&mut self.input)
                        .w_fill()
                        .mono()
                        .clearable()
                        .aria_label("时间戳或本地日期时间")
                        .placeholder("秒、毫秒或 YYYY-MM-DD HH:mm:ss")
                        .response();
                    if std::mem::take(&mut self.focus) {
                        ui.focus(&field);
                    }
                    if ui
                        .button("转换")
                        .icon(Icon::ArrowLeftRight)
                        .primary()
                        .clicked()
                        || field.submitted()
                        || execute
                    {
                        self.run();
                    } else if field.changed() {
                        self.edited();
                    }
                });
                ui.row().w_fill().gap(4).items_center().children(|ui| {
                    if ui.button("现在").icon(Icon::Clock).small().clicked() {
                        self.input = chrono::Local::now().timestamp_millis().to_string();
                        self.run();
                    }
                    if ui
                        .button("今天零点")
                        .icon(Icon::Calendar)
                        .small()
                        .ghost()
                        .clicked()
                    {
                        self.input = chrono::Local::now().format("%Y-%m-%d").to_string();
                        self.run();
                    }
                    if ui.button("示例").small().ghost().clicked() {
                        self.example();
                    }
                });
            });
        } else {
            self.focus = false;
            if ui.button("刷新时间").icon(Icon::Refresh).small().clicked() || execute {
                self.run();
            }
        }
        if !self.error.is_empty() {
            self.problem(ui);
            return;
        }
        let Some(time) = &self.time else {
            ui.text("输入后自动转换，或点击「现在」获取当前时间。")
                .muted()
                .w_fill();
            return;
        };
        let mut refill = None;
        ui.column().w_fill().gap(10).children(|ui| {
            ui.row().w_fill().items_center().children(|ui| {
                ui.text("转换结果").font_semibold().w_fill();
                if ui
                    .button("复制全部")
                    .icon(Icon::Copy)
                    .small()
                    .ghost()
                    .clicked()
                {
                    ctx.copy_text(&self.output);
                }
            });
            ui.column()
                .w_fill()
                .rounded_lg()
                .bg(t
                    .surface
                    .mix(t.accent, if t.is_dark() { 0.14 } else { 0.055 }))
                .px(14)
                .py(15)
                .gap(6)
                .children(|ui| {
                    ui.row().w_fill().items_center().gap(8).children(|ui| {
                        ui.text("本地时间").font_medium();
                        ui.text(format!("UTC{}", time.offset))
                            .muted()
                            .text_sm()
                            .w_fill();
                        if self.active.tool == Time && icon_button(ui, Icon::Undo, "回填本地时间")
                        {
                            refill = Some(time.local.clone());
                        }
                        copy(ui, ctx, "本地时间", &time.local);
                    });
                    ui.text(&time.local)
                        .mono()
                        .font_semibold()
                        .text_size(if compact { 17 } else { 22 })
                        .selectable()
                        .w_fill();
                });
            ui.column()
                .w_fill()
                .bordered()
                .rounded_lg()
                .px(14)
                .children(|ui| {
                    for (n, (label, value)) in [
                        ("UTC", &time.utc),
                        ("时间戳 · 秒", &time.seconds),
                        ("时间戳 · 毫秒", &time.millis),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if n > 0 {
                            ui.separator();
                        }
                        ui.row()
                            .w_fill()
                            .items_center()
                            .gap(6)
                            .py(if compact { 9 } else { 16 })
                            .children(|ui| {
                                if compact {
                                    ui.column().w_fill().gap(2).children(|ui| {
                                        ui.text(label).text_sm().muted();
                                        ui.text(value).mono().w_fill().selectable();
                                    });
                                } else {
                                    ui.text(label).muted().w(104);
                                    ui.text(value)
                                        .mono()
                                        .w_fill()
                                        .selectable()
                                        .text_size(if n == 0 { 13 } else { 16 });
                                }
                                // Only offer numeric values that the parser will interpret in the same unit.
                                let digits = value.trim_start_matches('-').len();
                                if self.active.tool == Time
                                    && ((n == 1 && digits <= 10) || (n == 2 && digits > 10))
                                    && icon_button(ui, Icon::Undo, &format!("回填{label}"))
                                {
                                    refill = Some(value.clone());
                                }
                                copy(ui, ctx, label, value);
                            });
                    }
                });
        });
        if let Some(value) = refill {
            self.input = value;
            self.focus = true;
            self.run();
        }
    }

    fn problem(&self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        ui.row()
            .w_fill()
            .p(12)
            .gap(8)
            .rounded_md()
            .bg(t.surface.mix(t.danger, 0.09))
            .children(|ui| {
                ui.icon(Icon::Alert).size(16).text_color(t.danger);
                ui.column().w_fill().gap(4).children(|ui| {
                    ui.text(format!("{}失败", self.active.action()))
                        .text_color(t.danger)
                        .font_semibold();
                    ui.text(&self.error).w_fill().selectable();
                });
            });
    }

    fn editor(&mut self, ui: &mut Ui<'_>, ctx: &PluginCtx<'_>, compact: bool, execute: bool) {
        let entry = self.active;
        let tool = entry.tool;
        let mut changed = false;
        let mut submit = execute;
        if !matches!(tool, Key | Ascii) {
            ui.column().w_fill().gap(6).children(|ui| {
                ui.row().w_fill().gap(2).items_center().children(|ui| {
                    ui.text(entry.label()).font_semibold().w_fill();
                    if !entry.sample.is_empty()
                        && !entry.tool.generator()
                        && ui.button("示例").small().ghost().clicked()
                    {
                        self.example();
                    }
                    if icon_button(ui, Icon::Trash, "清空输入和结果") {
                        self.input.clear();
                        self.extra.clear();
                        self.reset_result();
                        self.focus = true;
                    }
                });
                let field = ui
                    .text_input(&mut self.input)
                    .mono()
                    .w_fill()
                    .aria_label(entry.label())
                    .max_length(262144)
                    .placeholder(entry.sample);
                let field = if entry.single_line() {
                    field.clearable()
                } else {
                    field
                        .multiline(5)
                        .h(if entry.param.is_empty() { 160 } else { 96 })
                }
                .response();
                if std::mem::take(&mut self.focus) {
                    ui.focus(&field);
                }
                changed = field.changed();
                submit |= field.submitted() && entry.single_line();
                if !entry.param.is_empty() {
                    ui.text(entry.param).font_medium().muted();
                    let param = ui
                        .text_input(&mut self.extra)
                        .mono()
                        .w_fill()
                        .aria_label(entry.param)
                        .max_length(262144)
                        .when(tool.secret(), |field| field.password().revealable())
                        .when(tool == Compare, |field| field.multiline(3).h(88))
                        .response();
                    changed |= param.changed();
                    submit |= param.submitted() && tool != Compare;
                }
            });
        } else {
            self.focus = false;
        }
        if tool != Ascii {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                if ui
                    .button(entry.action())
                    .icon(if tool.generator() {
                        Icon::Refresh
                    } else {
                        Icon::Play
                    })
                    .primary()
                    .tooltip(format!("{} ({RUN_KEY})", entry.action()))
                    .clicked()
                    || submit
                {
                    self.run();
                } else if changed {
                    self.edited();
                }
                if tool == Key {
                    ui.text("32 字节随机密钥 · 十六进制").muted().text_sm();
                } else if matches!(tool, Password | Random | Uuid4 | Uuid7) {
                    let choices = if matches!(tool, Uuid4 | Uuid7) {
                        ["1", "5", "10"]
                    } else {
                        ["16", "24", "32"]
                    };
                    for size in choices {
                        if ui
                            .button(size)
                            .small()
                            .ghost()
                            .tooltip(format!("生成：{size}"))
                            .clicked()
                        {
                            self.input = size.into();
                            self.run();
                        }
                    }
                } else if !compact && !self.input.is_empty() {
                    ui.text(format!("{} 字节", self.input.len()))
                        .muted()
                        .text_sm();
                }
            });
        }
        ui.column().fill().gap(6).children(|ui| {
            if !self.error.is_empty() {
                ui.scroll().fill().children(|ui| self.problem(ui));
                return;
            }
            let empty = self.output.is_empty();
            ui.row().w_fill().items_center().gap(4).children(|ui| {
                ui.text(match tool {
                    Compare => "差异",
                    Schedule => "接下来的执行时间",
                    Ascii => "十进制 / HEX / 二进制 / 字符",
                    _ => "结果",
                })
                .font_semibold()
                .w_fill()
                .truncate();
                if !tool.generator()
                    && ui
                        .button("回填")
                        .icon(Icon::Undo)
                        .small()
                        .ghost()
                        .disabled(empty)
                        .tooltip("用结果替换输入")
                        .clicked()
                {
                    self.input = std::mem::take(&mut self.output);
                    self.reset_result();
                    self.focus = true;
                }
                if ui
                    .button("复制")
                    .icon(Icon::Copy)
                    .small()
                    .disabled(empty)
                    .tooltip("复制结果")
                    .clicked()
                {
                    ctx.copy_text(&self.output);
                }
            });
            let hint = if self.completed {
                match tool {
                    Match => "没有匹配项",
                    Compare => "两段文本相同",
                    _ => "结果为空",
                }
            } else if tool.generator() {
                "点击「生成」查看结果"
            } else {
                "处理结果将显示在这里"
            };
            ui.textarea(&mut self.output)
                .aria_label("结果")
                .read_only()
                .mono()
                .w_fill()
                .h_fill()
                .placeholder(hint);
        });
    }
}

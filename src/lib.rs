mod tools;
mod view;
use cpui::Ui;
use kite_sdk::{HostApi, Plugin, PluginCtx, export_plugin};
use std::{collections::BTreeSet, fs, path::PathBuf};
use tools::{ALL, Entry, Tool};

fn favorite_path() -> PathBuf {
    kite_core::usage::config_dir().join("ctool/favorites.json")
}
fn route(q: &str) -> (&'static Entry, &str) {
    let text = q.trim();
    if text.starts_with("https://") || text.starts_with("http://") {
        return (ALL.iter().find(|e| e.tool == Tool::ParseUrl).unwrap(), text);
    }
    let (key, value) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    if let Some(item) = ALL.iter().find(|e| {
        !key.is_empty() && (e.name.eq_ignore_ascii_case(key) || e.key.eq_ignore_ascii_case(key))
    }) {
        return (item, value);
    }
    (&ALL[0], text)
}
struct Toolbox {
    active: &'static Entry,
    search: String,
    favorites: BTreeSet<String>,
    starred: bool,
    input: String,
    extra: String,
    output: String,
    error: String,
    time: Option<tools::TimeResult>,
    completed: bool,
    show_menu: bool,
    ready: bool,
    focus: bool,
}
impl Toolbox {
    fn select(&mut self, e: &'static Entry, value: &str) {
        self.active = e;
        self.input = if value.is_empty() && e.tool.generator() {
            e.sample
        } else {
            value
        }
        .into();
        self.extra.clear();
        self.reset_result();
        self.focus = true;
        self.show_menu = false;
        if (!value.is_empty() && e.param.is_empty())
            || matches!(e.tool, Tool::Time | Tool::Ascii | Tool::Now)
        {
            self.run()
        }
    }
    fn reset_result(&mut self) {
        self.output.clear();
        self.error.clear();
        self.time = None;
        self.completed = false;
    }
    fn run(&mut self) {
        self.reset_result();
        let tool = self.active.tool;
        let result = if matches!(tool, Tool::Time | Tool::Now) {
            tools::time(if tool == Tool::Now { "" } else { &self.input }).map(|time| {
                let output = time.copy_all();
                self.time = Some(time);
                output
            })
        } else {
            tools::run(tool, &self.input, &self.extra)
        };
        match result {
            Ok(s) => {
                self.output = s;
                self.completed = true;
            }
            Err(e) => self.error = e.to_string(),
        }
    }
    fn edited(&mut self) {
        self.reset_result();
        let tool = self.active.tool;
        if !tool.generator()
            && !tool.secret()
            && !self.input.is_empty()
            && self.input.len() + self.extra.len() < 16384
            && (self.active.param.is_empty() || !self.extra.is_empty())
            && !matches!(
                tool,
                Tool::Compare | Tool::Schedule | Tool::Match | Tool::Replace | Tool::Gunzip
            )
        {
            self.run()
        }
    }
    fn example(&mut self) {
        self.input = self.active.sample.into();
        if self.extra.is_empty() {
            self.extra = match self.active.tool {
                Tool::DiffDates => "2026-01-01",
                Tool::Pointer => "/name",
                Tool::Match => r"\d+",
                Tool::Replace => r"\d+ → 2027",
                Tool::Compare => "Kite\nRust\nCPUI",
                _ => "",
            }
            .into();
        }
        self.edited();
        self.focus = true;
    }
    fn favorite(&mut self) -> std::io::Result<()> {
        let mut next = self.favorites.clone();
        if !next.remove(self.active.name) {
            next.insert(self.active.name.into());
        }
        let path = favorite_path();
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, serde_json::to_vec(&next)?)?;
        self.favorites = next;
        Ok(())
    }
}
impl Plugin for Toolbox {
    const ID: &'static str = "kite.ctool";
    const KEYWORD: &'static str = "ctool";
    const NAME: &'static str = "Ctool Plus";
    const DESCRIPTION: &'static str =
        "离线开发工具箱：时间戳、编解码、正则、数据、文本对比与单位换算";
    const ICON: &'static str = "Wrench";
    const ACCENT: u32 = 0x10BE9F;
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const COMMANDS: &'static [kite_sdk::PluginCommand] = tools::COMMANDS;
    fn new(_: &HostApi) -> Self {
        let favorites = fs::read(favorite_path())
            .ok()
            .and_then(|s| serde_json::from_slice(&s).ok())
            .unwrap_or_default();
        Self {
            active: &ALL[0],
            favorites,
            search: String::new(),
            input: String::new(),
            extra: String::new(),
            output: String::new(),
            error: String::new(),
            time: None,
            completed: false,
            show_menu: false,
            ready: false,
            focus: false,
            starred: false,
        }
    }
    fn ui(&mut self, ui: &mut Ui<'_>, ctx: &mut PluginCtx<'_>) {
        if !self.ready {
            self.ready = true;
            let (entry, value) = route(ctx.query());
            self.select(entry, value)
        }
        self.render(ui, ctx);
    }
}
export_plugin!(Toolbox);

#[cfg(test)]
mod tests {
    use super::*;
    use tools::{Tool::*, run};
    #[test]
    fn catalog() {
        let mut names = BTreeSet::new();
        for e in ALL {
            assert!(names.insert(e.name));
            let param = match e.tool {
                DiffDates => "2026-01-01",
                Pointer => "/name",
                Match => r"\d+",
                Replace => r"\d+ → a",
                Compare => "Kite",
                Hmac256 => "sample",
                Encrypt => "0000000000000000000000000000000000000000000000000000000000000000",
                Decrypt => continue,
                _ => "",
            };
            let output =
                run(e.tool, e.sample, param).unwrap_or_else(|err| panic!("{}: {err}", e.name));
            assert!(!output.is_empty(), "{}", e.name);
        }
        assert_eq!(names.len(), 79);
    }
    #[test]
    fn time_fields() {
        let time = tools::time("1700000000").unwrap();
        assert_eq!(time.source, "秒级时间戳");
        assert_eq!(time.utc, "2023-11-14T22:13:20+00:00");
        assert_eq!(time.millis, "1700000000000");
        let millis = tools::time("1700000000123").unwrap();
        assert_eq!(millis.source, "毫秒时间戳");
        assert_eq!(millis.seconds, time.seconds);
        assert_eq!(millis.copy_all(), run(Time, "1700000000123", "").unwrap());
        assert_eq!(tools::time("-1").unwrap().millis, "-1000");
        assert!(tools::time("2026-13-01").is_err());
    }
    #[test]
    fn roundtrips() {
        for (enc, dec) in [
            (B64, Un64),
            (B64url, Un64url),
            (EscapeUrl, UnescapeUrl),
            (Uni, UnUni),
            (Gzip, Gunzip),
            (ToHex, FromHex),
            (Html, Unhtml),
            (Bytes, FromBytes),
        ] {
            let text = "中文 🪁 & <x>+/?";
            assert_eq!(run(dec, &run(enc, text, "").unwrap(), "").unwrap(), text);
        }
        let key = run(Key, "", "").unwrap();
        let ciphertext = run(Encrypt, "示例", &key).unwrap();
        assert_eq!(run(Decrypt, &ciphertext, &key).unwrap(), "示例");
        assert!(run(Decrypt, &ciphertext, &run(Key, "", "").unwrap()).is_err());
    }
    #[test]
    fn launcher_commands_open_the_matching_tool() {
        assert_eq!(Toolbox::COMMANDS.len(), ALL.len());
        for (index, entry) in ALL.iter().enumerate() {
            // The exported catalog points to static strings in this library.
            let command = unsafe { kite_plugin_command(index).as_ref() }.unwrap();
            let key = unsafe { command.key.to_string() };
            assert_eq!(unsafe { command.title.to_string() }, entry.name);
            assert_eq!(route(&key).0.tool, entry.tool);
            assert_eq!(route(&key).1, "");
        }
        assert!(kite_plugin_command(ALL.len()).is_null());
    }
    #[test]
    fn routing() {
        assert_eq!(route("https://example.org").0.tool, ParseUrl);
        assert_eq!(route("1700000000").0.tool, Time);
        assert_eq!(route("b64 Kite").1, "Kite");
        assert_eq!(run(Chmod, "644", "").unwrap(), "rw-r--r--");
        assert!(run(Subnet, "1.2.3.4/33", "").is_err());
    }
}

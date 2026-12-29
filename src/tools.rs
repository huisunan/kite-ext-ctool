use aes_gcm::{
    Aes256Gcm, KeyInit, Nonce,
    aead::{Aead, AeadCore, OsRng},
};
use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use chrono::{Local, NaiveDate, NaiveDateTime, TimeZone};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use hmac::{Hmac, Mac};
use rand::Rng;
use serde_json::{Value, json};
use sha2::{Digest, Sha256, Sha512};
use std::{
    collections::HashSet,
    io::{Read, Write},
    net::Ipv4Addr,
};
use url::{Url, form_urlencoded};

type Result<T = String> = std::result::Result<T, Box<dyn std::error::Error>>;
macro_rules! catalog {
    ($($section:literal => {$($id:ident:$title:literal $(| $aliases:literal)?,$sample:expr $(,$param:literal)?;)*})*)=>{
        #[derive(Copy,Clone,PartialEq,Eq,Debug)]pub enum Tool{$($($id,)*)*}
        pub const ALL: &[Entry] = &[$($(Entry {
            tool: Tool::$id, key: stringify!($id), category: $section, name: $title,
            sample: $sample, param: concat!($($param)?),
        },)*)*];
        pub const COMMANDS: &[kite_sdk::PluginCommand] = &[$($(
            kite_sdk::PluginCommand::new(stringify!($id), $title, $section, concat!($($aliases)?)),
        )*)*];
    }
}
pub struct Entry {
    pub tool: Tool,
    pub key: &'static str,
    pub category: &'static str,
    pub name: &'static str,
    pub sample: &'static str,
    pub param: &'static str,
}
const DATA: &str = r#"{"name":"Kite","count":2}"#;
const LINES: &str = "Kite\n苹果\nKite\n\nRust";
const WEB: &str = "https://example.org/path?q=Kite&lang=zh";
catalog! {
    "时间"=>{
        Time:"时间戳互转" | "timestamp,unix,时间戳转换","1700000000";
        Now:"当前时间" | "now","";
        DiffDates:"日期差" | "日期计算,datediff","2026-12-31","起始日期 YYYY-MM-DD";
        Schedule:"Cron 预览","0 30 9 * * *";
    }
    "编解码"=>{
        B64:"Base64 编码" | "b64,base64encode,encode","Kite 风筝";
        Un64:"Base64 解码" | "un64,base64decode,decode","S2l0ZQ==";
        B64url:"Base64URL 编码" | "base64urlencode,encode","Kite";
        Un64url:"Base64URL 解码" | "base64urldecode,decode","S2l0ZQ";
        EscapeUrl:"URL 编码" | "urlencode,encode","你好 Kite!";
        UnescapeUrl:"URL 解码" | "urldecode,decode","%E4%BD%A0%E5%A5%BD%20Kite";
        Uni:"Unicode 编码","风筝 🪁";
        UnUni:"Unicode 解码",r"\u98ce\u7b5d";
        ToHex:"文本 → Hex","Kite";
        FromHex:"Hex → 文本","4b697465";
        HexB64:"Hex → Base64","4b697465";
        B64Hex:"Base64 → Hex","S2l0ZQ==";
        Html:"HTML 转义","<a href=\"/\">Kite</a>";
        Unhtml:"HTML 反转义","&lt;b&gt;Kite&lt;/b&gt;";
        Jwt:"JWT 查看（未验签）","e30.eyJuYW1lIjoiS2l0ZSJ9.";
        Gzip:"Gzip 压缩 → Base64","Kite";
        Gunzip:"Base64 → Gzip 解压","H4sIAAAAAAAC/8tIzcnJBwCGphA2BQAAAA==";
        Ascii:"ASCII 码表","";
        Bytes:"UTF-8 字节数组","风筝";
        FromBytes:"字节数组 → 文本","[75,105,116,101]";
    }
    "结构化数据"=>{
        Pretty:"JSON 格式化" | "jsonformat,format,pretty",DATA;
        Compact:"JSON 压缩" | "jsonminify,minify,compact",DATA;
        Quote:"JSON 字符串转义",DATA;
        Unquote:"JSON 字符串还原",r#""hello\nworld""#;
        Pointer:"JSON Pointer",DATA,"路径，例如 /name 或 /items/0";
        ToYaml:"JSON → YAML" | "json转yaml,json2yaml",DATA;
        FromYaml:"YAML → JSON" | "yaml转json,yaml2json","name: Kite\ncount: 2";
        ToCsv:"JSON → CSV" | "json转csv,json2csv",r#"[{"name":"Kite","id":1}]"#;
        FromCsv:"CSV → JSON" | "csv转json,csv2json","name,id\nKite,1";
        ToQuery:"JSON → URL 参数",DATA;
        FromQuery:"URL 参数 → JSON","name=Kite&count=2";
    }
    "文本"=>{
        Match:"正则匹配" | "regex,regexp,正则表达式","Kite 2026","正则表达式，例如 \\d+";
        Replace:"正则替换" | "regex,replace","Kite 2026","正则表达式 → 替换文本";
        Compare:"文本对比" | "diff,文本比较,文本差异","Kite\nRust","修改后的文本";
        Stats:"字符统计",LINES;
        Unique:"行去重",LINES;
        Sort:"行排序",LINES;
        Reverse:"倒序排列行",LINES;
        Trim:"清理行首尾空格","  Kite \n  Rust  ";
        RemoveEmpty:"删除空行",LINES;
        Number:"添加行号",LINES;
        Upper:"转大写","Kite tools";
        Lower:"转小写","KITE tools";
        Names:"变量命名转换","KiteToolBox";
        Reversed:"字符反转","Kite 风筝";
    }
    "安全与生成"=>{
        Sha1:"SHA-1 摘要" | "sha1,hash","Kite";
        Sha256Sum:"SHA-256 摘要" | "sha256,hash","Kite";
        Sha512Sum:"SHA-512 摘要" | "sha512,hash","Kite";
        Hmac256:"HMAC-SHA256","Kite","密钥（UTF-8）";
        Encrypt:"AES-GCM 加密","Kite","32 字节密钥（64 位十六进制）";
        Decrypt:"AES-GCM 解密","","32 字节密钥（64 位十六进制）";
        Key:"随机 AES 密钥","";
        Password:"密码生成" | "password,随机密码","24";
        Random:"随机字符串","16";
        Uuid4:"UUID v4","1";
        Uuid7:"UUID v7","1";
    }
    "网络与开发"=>{
        ParseUrl:"URL 解析",WEB;
        Subnet:"IPv4 子网计算","192.168.1.23/24";
        Ip:"IPv4 整数互转","192.168.1.1";
        Chmod:"Chmod 权限互转","755";
        Radix:"整数进制转换","0xFF";
        Rgb:"HEX → RGB" | "hex转rgb,hex2rgb,颜色转换","#4285f4";
        Color:"RGB → HEX" | "rgb转hex,rgb2hex,颜色转换","66, 133, 244";
        Calc:"算式求值","(2+3)*4";
    }
    "单位换算"=>{
        Length:"长度（米）","1";
        Area:"面积（平方米）","100";
        Volume:"体积（升）","1";
        Weight:"质量（千克）","1";
        Degrees:"温度（摄氏）","25";
        Speed:"速度（米/秒）","10";
        Duration:"时长（秒）","86400";
        Storage:"存储（字节）","1048576";
        Angle:"角度（度）","90";
        Pressure:"压力（帕）","101325";
        Power:"功率（瓦）","1000";
    }
}
use Tool::*;
impl Tool {
    pub fn secret(self) -> bool {
        matches!(self, Encrypt | Decrypt | Hmac256)
    }
    pub fn generator(self) -> bool {
        matches!(self, Now | Ascii | Password | Random | Key | Uuid4 | Uuid7)
    }
}
fn pretty(v: &Value) -> Result {
    Ok(serde_json::to_string_pretty(v)?)
}
fn unhex(s: &str) -> Result<Vec<u8>> {
    Ok(hex::decode(s.split_whitespace().collect::<String>())?)
}
fn csv_to_json(s: &str) -> Result {
    let mut reader = csv::Reader::from_reader(s.as_bytes());
    let header = reader.headers()?.clone();
    if header.iter().collect::<HashSet<_>>().len() != header.len() {
        return Err("CSV 表头重复".into());
    }
    let mut rows = vec![];
    let mut budget = 1_000_000usize;
    for row in reader.records() {
        let row = row?;
        budget = budget
            .checked_sub(header.as_slice().len() + row.as_slice().len() + header.len() * 8)
            .ok_or("转换结果过大")?;
        rows.push(Value::Object(
            header
                .iter()
                .zip(row.iter())
                .map(|(k, v)| (k.into(), v.into()))
                .collect(),
        ));
    }
    pretty(&Value::Array(rows))
}
fn json_to_csv(s: &str) -> Result {
    let rows: Vec<serde_json::Map<String, Value>> = serde_json::from_str(s)?;
    let keys: Vec<_> = rows.first().ok_or("请输入非空对象数组")?.keys().collect();
    let mut out = csv::Writer::from_writer(Vec::new());
    out.write_record(&keys)?;
    for row in &rows {
        if row.len() != keys.len() || keys.iter().any(|k| !row.contains_key(*k)) {
            return Err("各行字段不一致".into());
        }
        out.write_record(keys.iter().map(|k| match &row[*k] {
            Value::String(s) => s.clone(),
            v => v.to_string(),
        }))?;
    }
    Ok(String::from_utf8(out.into_inner()?)?)
}
pub struct TimeResult {
    pub source: &'static str,
    pub local: String,
    pub offset: String,
    pub utc: String,
    pub seconds: String,
    pub millis: String,
}

impl TimeResult {
    pub fn copy_all(&self) -> String {
        format!(
            "本地时间   {} {}\nUTC        {}\n秒         {}\n毫秒       {}",
            self.local, self.offset, self.utc, self.seconds, self.millis
        )
    }
}

pub fn time(raw: &str) -> Result<TimeResult> {
    if raw.len() > 262144 {
        return Err("单次输入上限 256 KiB".into());
    }
    let s = raw.trim();
    let source;
    let dt = if s.is_empty() {
        source = "当前时间";
        Local::now()
    } else if let Ok(n) = s.parse::<i64>() {
        let ms = if s.trim_start_matches('-').len() <= 10 {
            source = "秒级时间戳";
            n.checked_mul(1000).ok_or("时间戳超出范围")?
        } else {
            source = "毫秒时间戳";
            n
        };
        Local
            .timestamp_millis_opt(ms)
            .single()
            .ok_or("无效时间戳")?
    } else {
        source = "本地日期时间";
        let dt = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S%.f")
            .or_else(|_| {
                NaiveDate::parse_from_str(s, "%Y-%m-%d").map(|d| d.and_time(chrono::NaiveTime::MIN))
            })
            .map_err(|_| "请输入秒或毫秒时间戳，或本地日期时间，如 2026-01-01 09:30:00")?;
        dt.and_local_timezone(Local)
            .single()
            .ok_or("无效或不唯一的本地时间")?
    };
    Ok(TimeResult {
        source,
        local: dt.format("%Y-%m-%d %H:%M:%S%.3f").to_string(),
        offset: dt.format("%:z").to_string(),
        utc: dt.to_utc().to_rfc3339(),
        seconds: dt.timestamp().to_string(),
        millis: dt.timestamp_millis().to_string(),
    })
}
fn aes(s: &str, key: &str, encrypt: bool) -> Result {
    let cipher =
        Aes256Gcm::new_from_slice(&hex::decode(key.trim())?).map_err(|_| "请使用 32 字节密钥")?;
    if encrypt {
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        let encrypted = cipher
            .encrypt(&nonce, s.as_bytes())
            .map_err(|_| "加密失败")?;
        Ok(STANDARD.encode([nonce.as_slice(), &encrypted].concat()))
    } else {
        let packed = STANDARD.decode(s.trim())?;
        if packed.len() < 28 {
            return Err("数据过短".into());
        }
        let clear = cipher
            .decrypt(Nonce::from_slice(&packed[..12]), &packed[12..])
            .map_err(|_| "密钥不正确或数据已损坏")?;
        Ok(String::from_utf8(clear)?)
    }
}
fn chmod(s: &str) -> Result {
    let flags = "rwxrwxrwx";
    if s.len() == 3 && s.bytes().all(|b| (b'0'..=b'7').contains(&b)) {
        let n = u16::from_str_radix(s, 8)?;
        return Ok(flags
            .chars()
            .enumerate()
            .map(|(i, c)| if n & (256 >> i) != 0 { c } else { '-' })
            .collect());
    }
    if s.len() != 9 || !s.is_ascii() {
        return Err("请输入三位八进制或九位权限字符".into());
    }
    let mut n = 0;
    for (c, f) in s.chars().zip(flags.chars()) {
        if c != '-' && c != f {
            return Err("权限字符无效".into());
        }
        n = n * 2 + i32::from(c == f);
    }
    Ok(format!("{n:03o}"))
}
fn units(tool: Tool, s: &str) -> Result {
    let x = s.parse::<f64>()?;
    if !x.is_finite() {
        return Err("无效数字".into());
    }
    let list: &[(&str, f64)] = match tool {
        Length => &[
            ("千米", x / 1000.),
            ("厘米", x * 100.),
            ("毫米", x * 1000.),
            ("英寸", x / 0.0254),
            ("英尺", x / 0.3048),
            ("英里", x / 1609.344),
        ],
        Area => &[
            ("公顷", x / 10000.),
            ("平方千米", x / 1e6),
            ("平方英尺", x / 0.09290304),
            ("亩", x * 0.0015),
        ],
        Volume => &[
            ("毫升", x * 1000.),
            ("立方米", x / 1000.),
            ("美制加仑", x / 3.785411784),
        ],
        Weight => &[
            ("克", x * 1000.),
            ("吨", x / 1000.),
            ("斤", x * 2.),
            ("磅", x / 0.45359237),
        ],
        Degrees => &[("华氏度", x * 1.8 + 32.), ("开尔文", x + 273.15)],
        Speed => &[
            ("千米/时", x * 3.6),
            ("英里/时", x / 0.44704),
            ("节", x * 3600. / 1852.),
        ],
        Duration => &[
            ("毫秒", x * 1000.),
            ("分钟", x / 60.),
            ("小时", x / 3600.),
            ("天", x / 86400.),
        ],
        Storage => &[
            ("bit", x * 8.),
            ("KB", x / 1e3),
            ("MB", x / 1e6),
            ("KiB", x / 1024.),
            ("MiB", x / 1048576.),
            ("GiB", x / 1073741824.),
        ],
        Angle => &[
            ("弧度", x.to_radians()),
            ("转", x / 360.),
            ("角分", x * 60.),
        ],
        Pressure => &[
            ("千帕", x / 1000.),
            ("巴", x / 100000.),
            ("标准大气压", x / 101325.),
        ],
        Power => &[("千瓦", x / 1000.), ("英制马力", x / 745.699872)],
        _ => return Err("未知单位".into()),
    };
    Ok(list
        .iter()
        .map(|(name, n)| format!("{n}  {name}"))
        .collect::<Vec<_>>()
        .join("\n"))
}
fn transform_lines(tool: Tool, raw: &str) -> String {
    let mut lines = raw.lines().collect::<Vec<_>>();
    match tool {
        Unique => {
            let mut seen = HashSet::new();
            lines.retain(|s| seen.insert(*s))
        }
        Sort => lines.sort_unstable(),
        Reverse => lines.reverse(),
        Trim => lines.iter_mut().for_each(|s| *s = s.trim()),
        RemoveEmpty => lines.retain(|s| !s.trim().is_empty()),
        Number => {
            return lines
                .iter()
                .enumerate()
                .map(|(i, s)| format!("{}  {s}", i + 1))
                .collect::<Vec<_>>()
                .join("\n");
        }
        _ => unreachable!(),
    }
    lines.join("\n")
}
fn names(s: &str) -> Result {
    let split = regex::Regex::new(r"([a-z0-9])([A-Z])")?
        .replace_all(s, "$1 $2")
        .to_lowercase();
    let words = split
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    let cap = |s: &&str| {
        let mut chars = s.chars();
        chars.next().unwrap().to_uppercase().to_string() + chars.as_str()
    };
    let first = words.first().ok_or("请输入变量名")?;
    Ok([
        format!("{first}{}", words[1..].iter().map(cap).collect::<String>()),
        words.iter().map(cap).collect(),
        words.join("_"),
        words.join("-"),
        words.join("_").to_uppercase(),
    ]
    .join("\n"))
}
pub fn run(tool: Tool, raw: &str, param: &str) -> Result {
    if raw.len() + param.len() > 262144 {
        return Err("单次输入上限 256 KiB".into());
    }
    let s = raw.trim();
    let out = match tool {
        Time => time(s)?.copy_all(),
        Now => time("")?.copy_all(),
        DiffDates => format!(
            "{} 天",
            NaiveDate::parse_from_str(s, "%Y-%m-%d")?
                .signed_duration_since(NaiveDate::parse_from_str(param.trim(), "%Y-%m-%d")?)
                .num_days()
        ),
        Schedule => {
            let expr = if s.split_whitespace().count() == 5 {
                format!("0 {s}")
            } else {
                s.into()
            };
            let times = expr
                .parse::<cron::Schedule>()?
                .upcoming(Local)
                .take(10)
                .map(|d| d.to_string())
                .collect::<Vec<_>>();
            if times.is_empty() {
                return Err("没有未来的执行时间".into());
            }
            times.join("\n")
        }
        B64 => STANDARD.encode(raw),
        Un64 => String::from_utf8(STANDARD.decode(s)?)?,
        B64url => URL_SAFE_NO_PAD.encode(raw),
        Un64url => String::from_utf8(URL_SAFE_NO_PAD.decode(s.trim_end_matches('='))?)?,
        EscapeUrl => form_urlencoded::byte_serialize(raw.as_bytes())
            .collect::<String>()
            .replace('+', "%20")
            .replace("%7E", "~"),
        UnescapeUrl => {
            let mut rest = raw.as_bytes();
            let mut bytes = vec![];
            while let Some((&b, tail)) = rest.split_first() {
                if b == b'%' {
                    let pair = tail.get(..2).ok_or("转义序列不完整")?;
                    bytes.push(hex::decode(pair)?[0]);
                    rest = &tail[2..]
                } else {
                    bytes.push(b);
                    rest = tail
                }
            }
            String::from_utf8(bytes)?
        }
        Uni => raw.encode_utf16().map(|c| format!("\\u{c:04x}")).collect(),
        UnUni => serde_json::from_str::<String>(&format!("\"{}\"", raw.replace('"', "\\\"")))?,
        ToHex => hex::encode(raw),
        FromHex => String::from_utf8(unhex(s)?)?,
        HexB64 => STANDARD.encode(unhex(s)?),
        B64Hex => hex::encode(STANDARD.decode(s)?),
        Html => raw
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&#39;"),
        Unhtml => raw
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&apos;", "'")
            .replace("&amp;", "&"),
        Jwt => {
            let parts = s.split('.').collect::<Vec<_>>();
            if parts.len() != 3 {
                return Err("JWT 应包含三段".into());
            }
            let read = |v: &str| -> Result<Value> {
                Ok(serde_json::from_slice(&URL_SAFE_NO_PAD.decode(v)?)?)
            };
            pretty(&json!({"header":read(parts[0])?,"payload":read(parts[1])?}))?
        }
        Gzip => {
            let mut zip = GzEncoder::new(Vec::new(), Compression::default());
            zip.write_all(raw.as_bytes())?;
            STANDARD.encode(zip.finish()?)
        }
        Gunzip => {
            let data = STANDARD.decode(s)?;
            let mut text = String::new();
            GzDecoder::new(data.as_slice())
                .take(1048577)
                .read_to_string(&mut text)?;
            text
        }
        Ascii => (0..128u8)
            .map(|i| format!("{i:3}   0x{i:02X}   {i:08b}   {:?}", i as char))
            .collect::<Vec<_>>()
            .join("\n"),
        Bytes => serde_json::to_string(raw.as_bytes())?,
        FromBytes => String::from_utf8(serde_json::from_str(s)?)?,
        Pretty => pretty(&serde_json::from_str(s)?)?,
        Compact => serde_json::to_string(&serde_json::from_str::<Value>(s)?)?,
        Quote => serde_json::to_string(raw)?,
        Unquote => serde_json::from_str(s)?,
        Pointer => pretty(
            serde_json::from_str::<Value>(s)?
                .pointer(param)
                .ok_or("路径不存在")?,
        )?,
        ToYaml => yaml_serde::to_string(&serde_json::from_str::<Value>(s)?)?,
        FromYaml => pretty(&yaml_serde::from_str(s)?)?,
        ToCsv => json_to_csv(s)?,
        FromCsv => csv_to_json(raw)?,
        ToQuery => {
            let data: serde_json::Map<String, Value> = serde_json::from_str(s)?;
            let mut output = form_urlencoded::Serializer::new(String::new());
            for (k, v) in data {
                output.append_pair(
                    &k,
                    &match v {
                        Value::String(s) => s,
                        _ => v.to_string(),
                    },
                );
            }
            output.finish()
        }
        FromQuery => {
            let mut obj = serde_json::Map::new();
            for (k, v) in form_urlencoded::parse(s.trim_start_matches('?').as_bytes()) {
                let entry = obj.entry(k.into_owned()).or_insert(Value::Null);
                let value = Value::String(v.into_owned());
                match entry {
                    Value::Null => *entry = value,
                    Value::Array(a) => a.push(value),
                    old => *old = Value::Array(vec![old.take(), value]),
                }
            }
            pretty(&Value::Object(obj))?
        }
        Match | Replace => {
            let (pat, repl) = if tool == Replace {
                param
                    .split_once('→')
                    .ok_or("以 → 分隔正则表达式和替换文本")?
            } else {
                (param, "")
            };
            if pat.trim().is_empty() || pat.len() > 1024 || raw.len() > 32768 {
                return Err("请检查正则表达式，匹配文本限 32 KiB".into());
            }
            let re = regex::RegexBuilder::new(pat.trim())
                .size_limit(1 << 20)
                .build()?;
            if tool == Match {
                re.find_iter(raw)
                    .take(5000)
                    .map(|m| m.as_str())
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                let mut out = String::new();
                let mut pos = 0;
                for m in re.find_iter(raw) {
                    out.push_str(&raw[pos..m.start()]);
                    out.push_str(repl.trim());
                    pos = m.end();
                    if out.len() > 1048576 {
                        return Err("替换结果过大".into());
                    }
                }
                out.push_str(&raw[pos..]);
                out
            }
        }
        Compare => similar::TextDiff::configure()
            .timeout(std::time::Duration::from_millis(250))
            .diff_lines(raw, param)
            .unified_diff()
            .header("原文", "修改后")
            .to_string(),
        Stats => format!(
            "字符：{}\nUTF-8 字节：{}\n行数：{}\n非空白字符：{}",
            raw.chars().count(),
            raw.len(),
            raw.lines().count(),
            raw.chars().filter(|c| !c.is_whitespace()).count()
        ),
        Unique | Sort | Reverse | Trim | RemoveEmpty | Number => transform_lines(tool, raw),
        Upper => raw.to_uppercase(),
        Lower => raw.to_lowercase(),
        Names => names(s)?,
        Reversed => raw.chars().rev().collect(),
        Sha1 => hex::encode(sha1::Sha1::digest(raw)),
        Sha256Sum => hex::encode(Sha256::digest(raw)),
        Sha512Sum => hex::encode(Sha512::digest(raw)),
        Hmac256 => {
            if param.is_empty() {
                return Err("请输入密钥".into());
            }
            let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(param.as_bytes())?;
            mac.update(raw.as_bytes());
            hex::encode(mac.finalize().into_bytes())
        }
        Encrypt | Decrypt => aes(raw, param, tool == Encrypt)?,
        Key => hex::encode(Aes256Gcm::generate_key(&mut OsRng)),
        Password | Random | Uuid4 | Uuid7 => {
            let n = s.parse::<usize>()?;
            if !(1..=1024).contains(&n) {
                return Err("请输入 1 到 1024 之间的整数".into());
            }
            if matches!(tool, Uuid4 | Uuid7) {
                (0..n)
                    .map(|_| {
                        if tool == Uuid4 {
                            uuid::Uuid::new_v4()
                        } else {
                            uuid::Uuid::now_v7()
                        }
                        .to_string()
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                let mut rng = rand::rng();
                let symbols =
                    b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*-_+=";
                let limit = if tool == Password { symbols.len() } else { 62 };
                (0..n)
                    .map(|_| symbols[rng.random_range(0..limit)] as char)
                    .collect()
            }
        }
        ParseUrl => {
            let u = Url::parse(s)?;
            pretty(
                &json!({"scheme":u.scheme(),"host":u.host_str(),"port":u.port_or_known_default(),"path":u.path(),"query":u.query(),"fragment":u.fragment()}),
            )?
        }
        Ip => {
            if s.contains('.') {
                u32::from(s.parse::<Ipv4Addr>()?).to_string()
            } else {
                Ipv4Addr::from(s.parse::<u32>()?).to_string()
            }
        }
        Subnet => {
            let (ip, prefix) = s.split_once('/').ok_or("请输入 IPv4/CIDR")?;
            let ip = u32::from(ip.parse::<Ipv4Addr>()?);
            let n = prefix.parse::<u32>()?;
            if n > 32 {
                return Err("前缀长度应为 0–32".into());
            }
            let mask = u32::MAX.checked_shl(32 - n).unwrap_or(0);
            format!(
                "网络地址：{}\n掩码：{}\n末地址：{}\n地址数：{}",
                Ipv4Addr::from(ip & mask),
                Ipv4Addr::from(mask),
                Ipv4Addr::from(ip | !mask),
                1u64 << (32 - n)
            )
        }
        Chmod => chmod(s)?,
        Radix => {
            let n = if let Some(v) = s.strip_prefix("0x") {
                u128::from_str_radix(v, 16)?
            } else if let Some(v) = s.strip_prefix("0b") {
                u128::from_str_radix(v, 2)?
            } else if let Some(v) = s.strip_prefix("0o") {
                u128::from_str_radix(v, 8)?
            } else {
                s.parse()?
            };
            format!("BIN  {n:b}\nOCT  {n:o}\nDEC  {n}\nHEX  {n:X}")
        }
        Rgb => {
            let bytes = hex::decode(s.trim_start_matches('#'))?;
            let [r, g, b] = bytes.as_slice() else {
                return Err("请输入六位颜色值".into());
            };
            format!("rgb({r}, {g}, {b})")
        }
        Color => {
            let parts = s
                .trim_start_matches("rgb(")
                .trim_end_matches(')')
                .split(',')
                .map(|v| v.trim().parse::<u8>())
                .collect::<std::result::Result<Vec<_>, _>>()?;
            if parts.len() != 3 {
                return Err("请输入三个 0–255 数值".into());
            }
            format!("#{}", hex::encode_upper(parts))
        }
        Calc => {
            if s.len() > 384 {
                return Err("算式过长".into());
            }
            kite_core::calc::evaluate(s).ok_or("无效算式")?
        }
        _ => units(tool, s)?,
    };
    if out.len() > 1048576 {
        return Err("结果超过 1 MiB".into());
    }
    Ok(out)
}

use clap::Parser;
use csv::WriterBuilder;
use serde_json;
use std::fs::File;
use std::path::Path;

mod json_mode;
use json_mode::ZhuanJi;

#[derive(Parser, Debug)]
struct Opts {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Parser, Debug)]
enum Cmd {
    #[command(name = "json", about = "json转换csv文件类型")]
    Json(JsonvOpts),
}

// 检查文件是否存在
fn check_file(f: &str) -> Result<String, String> {
    let path = Path::new(f);
    if path.exists() {
        Ok(f.into())
    } else {
        let s = format!("File not exists {}", f).into();
        Err(s)
    }
}

#[derive(Parser, Debug)]
struct JsonvOpts {
    #[arg(short, long, help="选择json文件", value_parser=check_file, required= true)]
    file: String,
    #[arg(short, long, help = "选择输出路径", required = true)]
    out_path: String,
    #[arg(short, long, help = "选择分隔符", default_value = ",")]
    mode: String,

    #[arg(long, help = "是否隐藏表头", default_value_t = false)]
    hide_head: bool,
}

impl JsonvOpts {
    fn run(self: JsonvOpts) {
        let f = File::open(self.file).unwrap();
        let v: Vec<ZhuanJi> = serde_json::from_reader(f).unwrap();
        // println!("{:?}", v);

        let delim = match self.mode.as_str() {
            "\\t" => b'\t', // 用户输入的是字面量 \t
            "\\n" => b'\n',
            "\\r" => b'\r',
            s => s.as_bytes().first().copied().unwrap_or(b','),
        };
        let file = File::create(Path::new(&self.out_path)).unwrap();
        let mut writer = WriterBuilder::new()
            .delimiter(delim)
            .has_headers(!self.hide_head)
            .from_writer(file);
        for d in &v {
            writer.serialize(d).unwrap();
        }
        let _ = writer.flush();
    }
}

fn main() {
    let opts = Opts::parse();
    println!("cli.name: {:?}", opts);

    println!("cli.name: {:?}", opts.cmd);
    match opts.cmd {
        Cmd::Json(opts) => opts.run(),
    }
}

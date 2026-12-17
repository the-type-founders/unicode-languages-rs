use std::fs::File;
use std::io::Write;
use std::path::Path;

#[derive(serde::Deserialize)]
struct Data {
    languages: Vec<Language>,
    whitespace_ranges: Vec<[u32; 2]>,
}

#[derive(serde::Deserialize)]
struct Language {
    code: String,
    name: Option<String>,
    script: String,
    ranges: Vec<[u32; 2]>,
    capitalized_ranges: Vec<[u32; 2]>,
    number_ranges: Vec<[u32; 2]>,
    punctuation_ranges: Vec<[u32; 2]>,
}

const DATA: &str = include_str!("vendor/cldr/data.json");

macro_rules! ok(($result:expr) => ($result.unwrap()));

fn main() {
    let root = ok!(std::env::var("OUT_DIR"));
    let path = Path::new(&root).join("data.rs");
    let mut file = ok!(File::create(&path));
    let data: Data = ok!(serde_json::from_str(DATA));
    let languages = data
        .languages
        .into_iter()
        .map(|language| {
            let total = language
                .ranges
                .iter()
                .map(|[start, end]| (end - start) as usize)
                .sum::<usize>();
            format!(
                "Record {{ code: {:?}, name: {:?}, script: {:?}, total: {total}, ranges: &[{}], \
                 capitalized_ranges: &[{}], number_ranges: &[{}], punctuation_ranges: &[{}] }}",
                language.code,
                language.name,
                language.script,
                write(language.ranges),
                write(language.capitalized_ranges),
                write(language.number_ranges),
                write(language.punctuation_ranges),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    ok!(writeln!(file, "const DATA: &[Record] = &[{languages}];"));
    ok!(writeln!(
        file,
        "const WHITESPACE: &[[u32; 2]] = &[{}];",
        write(data.whitespace_ranges),
    ));
}

fn write(ranges: Vec<[u32; 2]>) -> String {
    ranges
        .into_iter()
        .map(|[start, end]| format!("[{start},{}]", end - 1))
        .collect::<Vec<_>>()
        .join(",")
}

use std::fs::File;
use std::io::Write;
use std::path::Path;

#[derive(serde::Deserialize)]
struct Language {
    code: String,
    name: Option<String>,
    script: String,
    ranges: Vec<[u32; 2]>,
    capitalized_ranges: Vec<[u32; 2]>,
}

const DATA: &str = include_str!("vendor/cldr/data.json");

macro_rules! ok(($result:expr) => ($result.unwrap()));

fn main() {
    let root = ok!(std::env::var("OUT_DIR"));
    let path = Path::new(&root).join("data.rs");
    let mut file = ok!(File::create(&path));
    let data: Vec<Language> = ok!(serde_json::from_str(DATA));
    let data = data
        .into_iter()
        .map(|language| {
            let total = language
                .ranges
                .iter()
                .map(|[start, end]| (end - start) as usize)
                .sum::<usize>();
            let ranges = write(language.ranges);
            let capitalized_ranges = write(language.capitalized_ranges);
            format!(
                "({:?}, {:?}, {:?}, {total}, &[{ranges}], &[{capitalized_ranges}])",
                language.code, language.name, language.script,
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    ok!(write!(
        file,
        "const DATA: &[(&str, Option<&str>, &str, usize, &[[u32; 2]], &[[u32; 2]])] = &[{data}];",
    ));
}

fn write(ranges: Vec<[u32; 2]>) -> String {
    ranges
        .into_iter()
        .map(|[start, end]| format!("[{start},{}]", end - 1))
        .collect::<Vec<_>>()
        .join(",")
}

use std::{env, fs, path::Path};

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let src_dir = Path::new(&manifest_dir).join("src");

    if src_dir.exists() {
        fs::remove_dir_all(&src_dir).unwrap();
    }
    fs::create_dir(&src_dir).unwrap();

    let src_path = src_dir.join("main.rs");

    let generated = format!(
        r#"fn main() {{
    std::fs::write(
        r"{path}",
        "fn main() {{\n    println!(\"Hello, world!\");\n}}\n",
    ).unwrap();
}}
"#,
        path = src_path.display()
    );

    fs::write(&src_path, generated).unwrap();
}

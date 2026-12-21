use std::{fs, path::Path};

use rust_tales_core::{Error, Result};

const LAYERS: [&str; 4] = ["domain", "application", "ports", "adapters"];

const MAIN_RS: &str = r#"mod adapters;
mod application;
mod domain;
mod ports;

use rust_tales_server::{
    axum::{routing::get, Router},
    init_logging, Application, Config, Data, Result,
};

async fn hello() -> Data<&'static str> {
    Data {
        data: "Hello from Rust Tales",
    }
}

fn main() -> Result<()> {
    // Composition root: wire adapters to application services here.
    let config = Config::load("config")?;
    init_logging(&config.logging)?;

    Application::new(&config.server)
        .routes(Router::new().route("/hello", get(hello)))
        .run()
}
"#;

pub fn create(name: &str) -> Result<()> {
    validate_name(name)?;

    let root = Path::new(name);
    // create_dir fails if the folder exists, so nothing gets overwritten.
    fs::create_dir(root).map_err(|e| Error::io(format!("cannot create {name}"), e))?;

    for dir in ["src", "config"] {
        make_dir(&root.join(dir))?;
    }
    for layer in LAYERS {
        let dir = root.join("src").join(layer);
        make_dir(&dir)?;
        write(&dir.join("mod.rs"), &format!("//! The {layer} layer.\n"))?;
    }

    write(&root.join("src/main.rs"), MAIN_RS)?;
    let server = concat!(env!("CARGO_MANIFEST_DIR"), "/../rust_tales_server");
    write(
        &root.join("Cargo.toml"),
        &format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
             [dependencies]\nrust_tales_server = {{ path = '{server}' }}\n\n[workspace]\n"
        ),
    )?;
    write(
        &root.join("config/config.toml"),
        &format!(
            "[app]\nname = \"{name}\"\n\n[server]\nhost = \"127.0.0.1\"\nport = 8080\n\n\
             [logging]\nlevel = \"info\"\nformat = \"pretty\"\n"
        ),
    )?;
    write(&root.join(".gitignore"), "/target/\n/config/local.toml\n")
}

fn validate_name(name: &str) -> Result<()> {
    let starts_ok = name.starts_with(|c: char| c.is_ascii_lowercase());
    let chars_ok = name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');

    if starts_ok && chars_ok {
        Ok(())
    } else {
        Err(Error::Validation(
            "name must start with a lowercase letter and use only a-z, 0-9, '-', '_'".into(),
        ))
    }
}

fn make_dir(path: &Path) -> Result<()> {
    fs::create_dir(path).map_err(|e| Error::io(format!("cannot create {}", path.display()), e))
}

fn write(path: &Path, content: &str) -> Result<()> {
    fs::write(path, content).map_err(|e| Error::io(format!("cannot write {}", path.display()), e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_checked() {
        assert!(validate_name("my-app").is_ok());
        assert!(validate_name("../app").is_err());
        assert!(validate_name("1app").is_err());
        assert!(validate_name("").is_err());
    }
}

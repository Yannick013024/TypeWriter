//! Helpers for the tests of the TypeWriter Chicago pack.

mod pdf;
pub mod samples;

pub use pdf::{Line, Pdf, assert_close};

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, process};

/// The folder of the pack.
pub fn pack() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// The Typst CLI on this computer. `TYPST` can point to another one.
pub fn typst() -> Command {
    Command::new(env::var_os("TYPST").unwrap_or_else(|| "typst".into()))
}

/// A temporary folder with a document that can use the pack as
/// `@local/typewriter-chicago`. It is deleted when the test ends.
pub struct Project {
    dir: PathBuf,
}

impl Project {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = env::temp_dir().join(format!("chicago-{}-{number}", process::id()));
        let versions = dir.join("packages/local/typewriter-chicago");
        fs::create_dir_all(&versions).unwrap();
        std::os::unix::fs::symlink(pack(), versions.join("1.0.0")).unwrap();
        Self { dir }
    }

    pub fn path(&self) -> &Path {
        &self.dir
    }

    /// Adds a file next to the document.
    pub fn file(self, name: &str, contents: &str) -> Self {
        fs::write(self.dir.join(name), contents).unwrap();
        self
    }

    /// Runs a Typst command that sees only the pack and the bundled fonts.
    pub fn typst(&self, arguments: &[&str]) -> Output {
        typst()
            .args(arguments)
            .current_dir(&self.dir)
            .env("TYPST_PACKAGE_PATH", self.dir.join("packages"))
            .env("TYPST_PACKAGE_CACHE_PATH", self.dir.join("cache"))
            .env("TYPST_FONT_PATHS", pack().join("../../assets/fonts"))
            .env("TYPST_IGNORE_SYSTEM_FONTS", "true")
            .output()
            .unwrap()
    }

    /// Compiles a document and gives the error message if that fails. Panics on
    /// a warning, such as a layout that does not converge.
    pub fn try_compile(&self, document: &str) -> Result<PathBuf, String> {
        fs::write(self.dir.join("main.typ"), document).unwrap();
        let output = self.typst(&["compile", "main.typ", "main.pdf"]);
        let messages = String::from_utf8(output.stderr).unwrap();
        if !output.status.success() {
            return Err(messages);
        }
        // The bundled fonts replace this one, so its absence is expected
        let unexpected = messages
            .split("warning: ")
            .skip(1)
            .find(|warning| !warning.starts_with("unknown font family: times new roman"));
        assert!(unexpected.is_none(), "{messages}");
        Ok(self.dir.join("main.pdf"))
    }

    /// Compiles `body` with the template and gives the contents of the PDF.
    /// `arguments` come after a title and an author.
    pub fn render(&self, arguments: &str, body: &str) -> Pdf {
        let document = format!(
            "#import \"@local/typewriter-chicago:1.0.0\": *\n\
             #show: chicago.with(title: [Reizen en regels], author: [Sam Voorbeeld], {arguments})\n\
             {body}"
        );
        match self.try_compile(&document) {
            Ok(path) => Pdf::read(&path),
            Err(error) => panic!("{error}"),
        }
    }
}

impl Default for Project {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// Compiles a document without other files.
pub fn render(arguments: &str, body: &str) -> Pdf {
    Project::new().render(arguments, body)
}

/// Compiles `body` in English, followed by a bibliography with the `.bib`
/// entries `entries`.
pub fn cite(entries: &str, body: &str) -> Pdf {
    cite_with("lang: \"en\"", entries, body)
}

/// Like `cite`, with other arguments for the template. Without any, the
/// document is in Dutch.
pub fn cite_with(arguments: &str, entries: &str, body: &str) -> Pdf {
    render_with_sources("references.bib", arguments, entries, body)
}

/// Like `cite`, with entries in the YAML format of Typst.
pub fn cite_yaml(entries: &str, body: &str) -> Pdf {
    render_with_sources("references.yml", "lang: \"en\"", entries, body)
}

fn render_with_sources(file: &str, arguments: &str, entries: &str, body: &str) -> Pdf {
    let body = format!("{body}\n\n#bibliography(read(\"{file}\", encoding: none))");
    Project::new().file(file, entries).render(arguments, &body)
}

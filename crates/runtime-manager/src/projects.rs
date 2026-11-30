//! Detection, launch profiles, and minimal project creation.
use crate::RuntimeManager;
use anyhow::{bail, Context, Result};
use dockon_core::{HealthCheck, LaunchArg, Manifest, RuntimeInstallation, ServiceSpec};
use serde::Serialize;
use std::{
    io::{Read, Write},
    path::Path,
};

#[derive(Debug, Serialize)]
pub struct Detection {
    pub root: std::path::PathBuf,
    pub profiles: Vec<Profile>,
    pub versions: std::collections::BTreeMap<String, String>,
    pub dependency_files: Vec<String>,
    pub preset: Option<dockon_core::ProjectPreset>,
}
#[derive(Debug, Serialize)]
pub struct Profile {
    pub id: String,
    pub runtime: String,
    pub evidence: String,
}

fn read(path: &Path) -> Result<String> {
    let mut text = String::new();
    std::fs::File::open(path)?
        .take(1024 * 1024 + 1)
        .read_to_string(&mut text)?;
    if text.len() > 1024 * 1024 {
        bail!("Project metadata exceeds 1 MiB");
    }
    Ok(text)
}
fn child(root: &Path, name: &str) -> Result<std::path::PathBuf> {
    let value = dunce::canonicalize(root.join(name))?;
    if !value.starts_with(root) {
        bail!("Project entry point escapes the selected source directory");
    }
    Ok(value)
}
pub fn detect(root: &Path) -> Result<Detection> {
    if !root.is_absolute() {
        bail!("Select an absolute project directory");
    }
    let root = dunce::canonicalize(root)?;
    if !root.is_dir() {
        bail!("Project root is not a directory");
    }
    let mut profiles = vec![];
    let mut versions = std::collections::BTreeMap::new();
    let mut add = |id: &str, runtime: &str, evidence: &str| {
        profiles.push(Profile {
            id: id.into(),
            runtime: runtime.into(),
            evidence: evidence.into(),
        })
    };
    for entry in ["server.mjs", "server.js", "app.js", "index.js"] {
        if root.join(entry).is_file() {
            child(&root, entry)?;
            add(&format!("node:{entry}"), "node", entry);
        }
    }
    if let Ok(path) = child(&root, "package.json") {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&read(&path)?) {
            if let Some(version) = value["engines"]["node"].as_str().filter(|v| v.len() <= 100) {
                versions.insert("node".into(), version.into());
            }
            if value["devDependencies"]["vite"].is_string()
                || value["dependencies"]["vite"].is_string()
            {
                add("node:vite", "node", "package.json");
            }
        }
    }
    if let Ok(path) = child(&root, ".nvmrc") {
        let hint = read(&path)?;
        if !hint.trim().is_empty() && hint.trim().len() < 80 {
            versions.insert("node".into(), hint.trim().into());
        }
    }
    if let Ok(path) = child(&root, "composer.json") {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&read(&path)?) {
            if let Some(version) = value["require"]["php"].as_str().filter(|v| v.len() <= 100) {
                versions.insert("php".into(), version.into());
            }
        }
    }
    if let Ok(path) = child(&root, "pyproject.toml") {
        if let Some(hint) = read(&path)?
            .lines()
            .find_map(|line| {
                let (key, value) = line.split_once('=')?;
                (key.trim() == "requires-python")
                    .then(|| value.trim().trim_matches(['\'', '"']).to_owned())
            })
            .filter(|hint| !hint.is_empty() && hint.len() <= 100)
        {
            versions.insert("python".into(), hint);
        }
    }
    if let Ok(path) = child(&root, "manage.py") {
        if read(&path)?.contains("django") {
            add("python:django", "python", "manage.py");
        }
    } else if let Ok(path) = child(&root, "app.py") {
        if read(&path)?.contains("flask") {
            add("python:flask", "python", "app.py");
        }
    }
    if let Ok(path) = child(&root, "pubspec.yaml") {
        if read(&path)?.contains("sdk: flutter") && child(&root, "web/index.html").is_ok() {
            add("flutter:web", "flutter", "pubspec.yaml");
        }
    }
    if let Ok(path) = child(&root, "pom.xml") {
        if read(&path)?.contains("spring-boot")
            && child(&root, if cfg!(windows) { "mvnw.cmd" } else { "mvnw" }).is_ok()
        {
            add("java:spring", "java", "pom.xml");
        }
    }
    if root.join("artisan").is_file() {
        child(&root, "artisan")?;
        add("php:laravel", "php", "artisan");
    }
    if root.join("public/index.php").is_file() {
        child(&root, "public/index.php")?;
        add("php:public", "php", "public/index.php");
        if cfg!(windows) {
            add("apache:php", "apache", "public/index.php");
            add("nginx:php", "nginx", "public/index.php");
        }
    } else if root.join("webroot/index.php").is_file() {
        child(&root, "webroot/index.php")?;
        add("php:cakephp", "php", "webroot/index.php");
        if cfg!(windows) {
            add("apache:php", "apache", "webroot/index.php");
            add("nginx:php", "nginx", "webroot/index.php");
        }
    } else if root.join("index.php").is_file() {
        child(&root, "index.php")?;
        add("php:root", "php", "index.php");
    }
    let projects = std::fs::read_dir(&root)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|v| v == "csproj"))
        .collect::<Vec<_>>();
    if projects.len() == 1 {
        child(&root, &projects[0].file_name().to_string_lossy())?;
        add(
            "dotnet:web",
            "dotnet",
            &projects[0].file_name().to_string_lossy(),
        );
    }
    if root.join("go.mod").is_file() {
        child(&root, "go.mod")?;
        add("go:run", "go", "go.mod");
    }
    if root.join("Cargo.toml").is_file() {
        child(&root, "Cargo.toml")?;
        add("rust:run", "rust", "Cargo.toml");
    }
    if root.join("index.html").is_file() {
        child(&root, "index.html")?;
        add("python:static", "python", "index.html");
    }
    if root.join("public/index.html").is_file() {
        child(&root, "public/index.html")?;
        if cfg!(windows) {
            add("apache:static", "apache", "public/index.html");
        }
        add("nginx:static", "nginx", "public/index.html");
    }
    let dependency_files = [
        "composer.lock",
        "composer.json",
        "package-lock.json",
        "package.json",
        "requirements.txt",
        "pyproject.toml",
        "pubspec.lock",
        "pubspec.yaml",
    ]
    .into_iter()
    .filter(|name| child(&root, name).is_ok())
    .map(str::to_owned)
    .collect();
    let preset = child(&root, "dockon.json")
        .ok()
        .and_then(|path| read(&path).ok())
        .and_then(|source| serde_json::from_str::<dockon_core::ProjectPreset>(&source).ok())
        .filter(|preset| preset.validate().is_ok());
    Ok(Detection {
        root,
        profiles,
        versions,
        dependency_files,
        preset,
    })
}
pub(crate) fn php_extensions(root: &Path) -> Vec<&'static str> {
    [
        "curl",
        "fileinfo",
        "intl",
        "mbstring",
        "openssl",
        "pdo_mysql",
        "pdo_pgsql",
        "pdo_sqlite",
        "sqlite3",
        "mysqli",
        "zip",
    ]
    .into_iter()
    .filter(|name| root.join("ext").join(format!("php_{name}.dll")).is_file())
    .collect()
}

pub(crate) fn validate_identity(id: &str, name: &str) -> Result<()> {
    if id.is_empty()
        || id.len() > 64
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        bail!("Invalid project id");
    }
    if name.trim().is_empty() || name.len() > 200 {
        bail!("Invalid project name");
    }
    Ok(())
}
pub(crate) fn manifest(
    id: &str,
    name: &str,
    root: &Path,
    installation: &RuntimeInstallation,
    profile: &str,
) -> Result<Manifest> {
    validate_identity(id, name)?;
    let mut args: Vec<LaunchArg> = vec![];
    match profile {
        "apache:static" | "nginx:static" | "apache:php" | "nginx:php" => {}
        "node:vite" => args.extend(["node_modules/vite/bin/vite.js".into(), "--host".into(), "127.0.0.1".into(), "--strictPort".into(), LaunchArg::template("--port=${DOCKON_PORT}")]),
        "python:django" => args.extend(["manage.py".into(), "runserver".into(), "--noreload".into(), LaunchArg::template("127.0.0.1:${DOCKON_PORT}")]),
        "python:flask" => args.extend(["-m".into(), "flask".into(), "--app".into(), "app".into(), "run".into(), "--host=127.0.0.1".into(), LaunchArg::template("--port=${DOCKON_PORT}")]),
        "flutter:web" => args.extend(["run".into(), "--release".into(), "-d".into(), "web-server".into(), "--web-hostname=127.0.0.1".into(), LaunchArg::template("--web-port=${DOCKON_PORT}")]),
        "java:spring" => args.extend(["spring-boot:run".into(), LaunchArg::template("-Dspring-boot.run.arguments=--server.address=127.0.0.1 --server.port=${DOCKON_PORT}")]),
        "java:basic" => args.push("Main.java".into()),
        p if p.starts_with("node:") => {
            child(root, &p[5..])?;
            args.push(p[5..].into());
        }
        "php:laravel" => {
            args.extend([
                "artisan".into(),
                "serve".into(),
                "--host=127.0.0.1".into(),
                LaunchArg::template("--port=${DOCKON_PORT}"),
            ]);
        }
        "php:root" | "php:public" | "php:cakephp" => {
            args.extend([
                "-S".into(),
                LaunchArg::template("127.0.0.1:${DOCKON_PORT}"),
                "-t".into(),
                match profile {
                    "php:public" => "public".into(),
                    "php:cakephp" => "webroot".into(),
                    _ => ".".into(),
                },
            ]);
        }
        "dotnet:web" => args.extend([
            "run".into(),
            "--no-launch-profile".into(),
            "--".into(),
            "--urls".into(),
            LaunchArg::template("http://127.0.0.1:${DOCKON_PORT}"),
        ]),
        "go:run" => args.extend(["run".into(), ".".into()]),
        "rust:run" => args.extend(["run".into(), "--offline".into()]),
        "python:static" => args.extend([
            "-m".into(),
            "http.server".into(),
            LaunchArg::template("${DOCKON_PORT}"),
            "--bind".into(),
            "127.0.0.1".into(),
        ]),
        _ => bail!("Unsupported launch profile"),
    }
    let manifest: Manifest = serde_json::from_value(
        serde_json::json!({"schema_version":1,"id":id,"name":name,"root":root,"executable":installation.executable,"args":args,"runtime":{"installation_id":installation.id,"isolated_python":installation.runtime=="python"},"health":{"type":"http","path":"/"},"startup_timeout_seconds":if matches!(installation.runtime.as_str(), "flutter" | "java" | "python") {300} else {120}}),
    )?;
    manifest.validate()?;
    Ok(manifest)
}
pub async fn import(
    manager: &RuntimeManager,
    id: &str,
    name: &str,
    root: &Path,
    installation_id: &str,
    profile: &str,
) -> Result<Manifest> {
    let installation = manager.selected(installation_id).await?;
    let detection = detect(root)?;
    if !detection
        .profiles
        .iter()
        .any(|p| p.id == profile && p.runtime == installation.runtime)
    {
        bail!("Launch profile and selected runtime do not match detected project files");
    }
    // Existing source and dependency files are never rewritten during import.
    if installation.runtime == "dotnet" && root.join("global.json").is_file() {
        let config: serde_json::Value =
            serde_json::from_str(&read(&child(&detection.root, "global.json")?)?)?;
        if config["sdk"]["version"].as_str() != Some(&installation.version) {
            bail!("global.json SDK differs from the selected runtime; select the pinned SDK or edit the project explicitly");
        }
    }
    let mut result = manifest(id, name, &detection.root, &installation, profile)?;
    result.template = match profile {
        "java:spring" => Some("spring-boot".into()),
        "node:vite" => Some("vite-import".into()),
        "python:django" => Some("django-import".into()),
        "flutter:web" => Some("flutter".into()),
        _ => None,
    };
    Ok(result)
}
pub async fn attach_php_cgi(
    manager: &RuntimeManager,
    manifest: &mut Manifest,
    profile: &str,
    installation_id: Option<&str>,
) -> Result<()> {
    if !matches!(profile, "apache:php" | "nginx:php") {
        if installation_id.is_some() {
            bail!("The selected profile does not use PHP CGI");
        }
        return Ok(());
    }
    let id = installation_id.context("Select an installed PHP CGI executable")?;
    let cgi = manager.selected(id).await?;
    if cgi.runtime != "php-cgi" {
        bail!("The selected runtime must be PHP CGI");
    }
    let service: ServiceSpec = serde_json::from_value(serde_json::json!({
        "id": "php-cgi",
        "executable": cgi.executable,
        "args": [
            "-d", "cgi.force_redirect=0",
            "-d", "cgi.fix_pathinfo=0",
            "-b", {"template": "127.0.0.1:${DOCKON_PORT}"}
        ],
        "runtime": {"installation_id": cgi.id},
        "health": HealthCheck::Tcp,
        "working_dir": if manifest.root.join("webroot/index.php").is_file() && !manifest.root.join("public").exists() { "webroot" } else { "public" }
    }))?;
    manifest.services.push(service);
    manifest.validate()
}

pub async fn create(
    manager: &RuntimeManager,
    id: &str,
    name: &str,
    root: &Path,
    installation_id: &str,
) -> Result<Manifest> {
    create_with_php(manager, id, name, root, installation_id, None).await
}

pub async fn create_with_php(
    manager: &RuntimeManager,
    id: &str,
    name: &str,
    root: &Path,
    installation_id: &str,
    php_cgi: Option<&str>,
) -> Result<Manifest> {
    validate_identity(id, name)?;
    if !root.is_absolute() || root.exists() {
        bail!("New project path must be absolute and must not already exist");
    }
    let installation = manager.selected(installation_id).await?;
    if php_cgi.is_some()
        && !(installation.runtime == "nginx"
            || (installation.runtime == "apache" && crate::supports_apache(&installation)))
    {
        bail!("Choose Apache or Nginx for PHP FastCGI");
    }
    if let Some(id) = php_cgi {
        if manager.selected(id).await?.runtime != "php-cgi" {
            bail!("The selected runtime must be PHP CGI");
        }
    }
    let mut files: Vec<(&str, String)> = vec![];
    let profile = match installation.runtime.as_str() {
        "apache" | "nginx" if php_cgi.is_some() => {
            files.push((
                "public/index.php",
                "<?php header('Content-Type: text/plain'); echo 'dockon · PHP '.PHP_VERSION;\n"
                    .into(),
            ));
            if installation.runtime == "apache" {
                "apache:php"
            } else {
                "nginx:php"
            }
        }
        "nginx" | "apache"
            if installation.runtime == "nginx" || crate::supports_apache(&installation) =>
        {
            let server = if installation.runtime == "nginx" {
                "Nginx"
            } else {
                "Apache"
            };
            files.push((
                "public/index.html",
                format!("<!doctype html><meta charset=\"utf-8\"><title>Dockon</title><h1>Dockon · {server}</h1>\n"),
            ));
            if installation.runtime == "nginx" {
                "nginx:static"
            } else {
                "apache:static"
            }
        }
        "node" => {
            files.push(("server.mjs", "import http from 'node:http';\nhttp.createServer((req,res)=>{res.setHeader('Content-Type','text/plain');res.end('dockon · Node.js '+process.version);}).listen(Number(process.env.PORT),'127.0.0.1');\n".into()));
            files.push((
                "package.json",
                "{\"private\":true,\"type\":\"module\"}\n".into(),
            ));
            "node:server.mjs"
        }
        "php" => {
            files.push((
                "index.php",
                "<?php header('Content-Type: text/plain'); echo 'dockon · PHP '.PHP_VERSION;\n"
                    .into(),
            ));
            "php:root"
        }
        "dotnet" => {
            let major = installation
                .version
                .split('.')
                .next()
                .context("Invalid SDK version")?;
            files.push(("DockonApp.csproj",format!("<Project Sdk=\"Microsoft.NET.Sdk.Web\"><PropertyGroup><TargetFramework>net{major}.0</TargetFramework><ImplicitUsings>enable</ImplicitUsings></PropertyGroup></Project>\n")));
            files.push(("Program.cs","var builder = WebApplication.CreateBuilder(args);\nvar app = builder.Build();\napp.MapGet(\"/\", () => \"dockon · .NET\");\napp.Run();\n".into()));
            files.push(("global.json",serde_json::to_string_pretty(&serde_json::json!({"sdk":{"version":installation.version,"rollForward":"disable","allowPrerelease":false}}))?));
            "dotnet:web"
        }
        "go" => {
            files.push(("go.mod", "module dockon.local/app\n\ngo 1.22\n".into()));
            files.push(("main.go","package main\nimport (\"fmt\";\"net/http\";\"os\")\nfunc main(){http.HandleFunc(\"/\",func(w http.ResponseWriter,r *http.Request){fmt.Fprint(w,\"dockon · Go\")});if err:=http.ListenAndServe(\"127.0.0.1:\"+os.Getenv(\"PORT\"),nil);err!=nil{panic(err)}}\n".into()));
            "go:run"
        }
        "python" => {
            files.push(("index.html","<!doctype html><meta charset=\"utf-8\"><title>dockon</title><h1>dockon · Python</h1>\n".into()));
            "python:static"
        }
        "java" => {
            files.push(("Main.java", "import com.sun.net.httpserver.HttpServer;\nimport java.net.InetSocketAddress;\npublic class Main { public static void main(String[] args) throws Exception { var s=HttpServer.create(new InetSocketAddress(\"127.0.0.1\", Integer.parseInt(System.getenv(\"PORT\"))),0); s.createContext(\"/\", e->{ byte[] body=\"Dockon - Java\".getBytes(); e.sendResponseHeaders(200,body.length); try (var out=e.getResponseBody()) { out.write(body); } }); s.start(); } }\n".into()));
            "java:basic"
        }
        "rust" => {
            files.push((
                "Cargo.toml",
                "[workspace]\n\n[package]\nname = \"dockon-app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"
                    .into(),
            ));
            files.push(("src/main.rs","use std::{io::{Read,Write},net::TcpListener};\nfn main(){let listener=TcpListener::bind(format!(\"127.0.0.1:{}\",std::env::var(\"PORT\").unwrap())).unwrap();for stream in listener.incoming(){if let Ok(mut stream)=stream{let _=stream.read(&mut [0u8;4096]);let body=\"dockon - Rust\";let _=write!(stream,\"HTTP/1.1 200 OK\\r\\nContent-Length: {}\\r\\nConnection: close\\r\\n\\r\\n{}\",body.len(),body);}}}\n".into()));
            "rust:run"
        }
        _ => bail!("Selected runtime has no project creation profile"),
    };
    let parent = root
        .parent()
        .context("Project parent directory is missing")?
        .canonicalize()?;
    if !parent.is_dir() {
        bail!("Select an existing parent directory");
    }
    // Exclusive directory creation protects existing source, including racing requests.
    std::fs::create_dir(root)?;
    for (name, contents) in files {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().context("File parent unavailable")?)?;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?;
        file.write_all(contents.as_bytes())?;
    }
    let root = dunce::canonicalize(root)?;
    let mut manifest = manifest(id, name, &root, &installation, profile)?;
    attach_php_cgi(manager, &mut manifest, profile, php_cgi).await?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join("dockon.json"))?;
    file.write_all(&serde_json::to_vec_pretty(&manifest)?)?;
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(label: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("dockon-projects-{label}-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn detect_identifies_node_vite_and_nvmrc() {
        let dir = TempDir::new("node-vite");
        std::fs::write(dir.0.join("server.mjs"), "console.log('hi');").unwrap();
        std::fs::write(
            dir.0.join("package.json"),
            r#"{"engines":{"node":">=20"},"devDependencies":{"vite":"^6.0.0"}}"#,
        )
        .unwrap();

        let first = detect(&dir.0).unwrap();
        let ids: Vec<_> = first.profiles.iter().map(|p| p.id.as_str()).collect();
        assert!(ids.contains(&"node:server.mjs"));
        assert!(ids.contains(&"node:vite"));
        assert_eq!(first.versions.get("node").map(String::as_str), Some(">=20"));
        assert!(first.dependency_files.iter().any(|f| f == "package.json"));

        std::fs::write(dir.0.join(".nvmrc"), "v22.11.0\n").unwrap();
        let second = detect(&dir.0).unwrap();
        assert_eq!(
            second.versions.get("node").map(String::as_str),
            Some("v22.11.0")
        );
    }

    #[test]
    fn detect_identifies_php_laravel_and_composer_version() {
        let dir = TempDir::new("php-laravel");
        std::fs::write(dir.0.join("artisan"), "#!/usr/bin/env php\n").unwrap();
        std::fs::create_dir_all(dir.0.join("public")).unwrap();
        std::fs::write(dir.0.join("public/index.php"), "<?php echo 'ok';").unwrap();
        std::fs::write(dir.0.join("composer.json"), r#"{"require":{"php":"^8.3"}}"#).unwrap();

        let detected = detect(&dir.0).unwrap();
        let ids: Vec<_> = detected.profiles.iter().map(|p| p.id.as_str()).collect();
        assert!(ids.contains(&"php:laravel"));
        assert!(ids.contains(&"php:public"));
        assert_eq!(
            detected.versions.get("php").map(String::as_str),
            Some("^8.3")
        );
        assert!(detected
            .dependency_files
            .iter()
            .any(|f| f == "composer.json"));
    }

    #[test]
    fn detect_identifies_python_django_flask_and_static_html() {
        let django_dir = TempDir::new("py-django");
        std::fs::write(
            django_dir.0.join("manage.py"),
            "from django.core.management import execute_from_command_line\n",
        )
        .unwrap();
        std::fs::write(
            django_dir.0.join("pyproject.toml"),
            "[project]\nrequires-python = \">=3.11\"\n",
        )
        .unwrap();
        std::fs::write(django_dir.0.join("requirements.txt"), "Django==5.1\n").unwrap();

        let django = detect(&django_dir.0).unwrap();
        assert!(django.profiles.iter().any(|p| p.id == "python:django"));
        assert_eq!(
            django.versions.get("python").map(String::as_str),
            Some(">=3.11")
        );
        assert!(django
            .dependency_files
            .iter()
            .any(|f| f == "requirements.txt"));

        let flask_dir = TempDir::new("py-flask");
        std::fs::write(flask_dir.0.join("app.py"), "from flask import Flask\n").unwrap();
        let flask = detect(&flask_dir.0).unwrap();
        assert!(flask.profiles.iter().any(|p| p.id == "python:flask"));

        let static_dir = TempDir::new("static-html");
        std::fs::write(static_dir.0.join("index.html"), "<h1>Root</h1>").unwrap();
        std::fs::create_dir_all(static_dir.0.join("public")).unwrap();
        std::fs::write(static_dir.0.join("public/index.html"), "<h1>Public</h1>").unwrap();
        let static_site = detect(&static_dir.0).unwrap();
        let ids: Vec<_> = static_site.profiles.iter().map(|p| p.id.as_str()).collect();
        assert!(ids.contains(&"python:static"));
        assert!(ids.contains(&"nginx:static"));
    }

    #[test]
    fn detect_loads_valid_dockon_preset_and_ignores_invalid_one() {
        let dir = TempDir::new("preset");
        std::fs::write(
            dir.0.join("dockon.json"),
            serde_json::json!({
                "schema_version": 1,
                "name": "Team Laravel",
                "runtime": {"runtime": "php", "version": "8.4.5"},
                "php_cgi": null,
                "composer": null,
                "java": null,
                "android_tools": null,
                "database": "postgres",
                "mail": true,
                "https": false,
                "tasks": ["dependencies"]
            })
            .to_string(),
        )
        .unwrap();

        let detected = detect(&dir.0).unwrap();
        let preset = detected.preset.expect("valid dockon.json preset");
        assert_eq!(preset.name, "Team Laravel");
        assert_eq!(preset.database.as_deref(), Some("postgres"));
        assert!(preset.mail);

        std::fs::write(
            dir.0.join("dockon.json"),
            r#"{"schema_version": 99, "name": "Invalid", "database": "sqlite", "mail": false, "https": false}"#,
        )
        .unwrap();
        assert!(detect(&dir.0).unwrap().preset.is_none());
    }

    #[test]
    fn detect_and_child_reject_relative_non_dir_and_path_escapes() {
        assert!(detect(Path::new("relative/path")).is_err());

        let base = TempDir::new("escape");
        let project = base.0.join("project");
        std::fs::create_dir_all(&project).unwrap();
        let outside = base.0.join("outside.js");
        std::fs::write(&outside, "console.log('outside');").unwrap();

        assert!(detect(&outside).is_err());

        let canonical_project = dunce::canonicalize(&project).unwrap();
        assert!(child(&canonical_project, "../outside.js").is_err());

        let installation = RuntimeInstallation {
            id: "node-22".into(),
            runtime: "node".into(),
            version: "22.11.0".into(),
            platform: "test".into(),
            root: base.0.clone(),
            executable: std::env::current_exe().unwrap(),
            source: "managed".into(),
            archive_hash: None,
            executable_hash: "0".repeat(64),
            signature_verified: true,
        };
        assert!(manifest(
            "app",
            "App",
            &canonical_project,
            &installation,
            "node:../outside.js"
        )
        .is_err());
    }

    #[test]
    fn validate_identity_accepts_valid_and_rejects_invalid_values() {
        validate_identity("my-app_01", "My App").unwrap();
        validate_identity(&"a".repeat(64), &"n".repeat(200)).unwrap();

        for bad_id in ["", &"a".repeat(65), "../escape", "bad id", "bad.id", "a/b"] {
            assert!(
                validate_identity(bad_id, "Valid Name").is_err(),
                "expected rejection for id {bad_id:?}"
            );
        }
        for bad_name in ["", "   ", &"n".repeat(201)] {
            assert!(
                validate_identity("valid-id", bad_name).is_err(),
                "expected rejection for name {bad_name:?}"
            );
        }
    }
}
